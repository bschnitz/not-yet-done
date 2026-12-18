# Smoke Tests

Central collection of manual smoke tests for not-yet-done. On every new
feature or larger refactor: add the matching tests here, not in separate
documents. The done markers (`[x]` / `[ ]`) stay in place so that one can
see what has been green at least once.

When a bug is found: stop, diagnose, fix or record it BEFORE moving on.
Findings that turn into separate tasks get a short note under the item.

## Jira ContentView — issue level (phase 1)

- [x] The list loads (`assignee = currentUser() ORDER BY updated DESC`)
- [x] `e` edits the issue (action `edit_full`, `InputSpec::Editor`) →
      3b template, any change, `:wq` → "X updated"
- [ ] Clear the summary → `:wq` → reopen with an error banner; the
      previous summary is restored automatically (no blank buffer any
      more — the user does not have to type blindly)
      → reopen suffix bug (`.md` instead of `.jira`) fixed in `main.rs`,
      re-test
- [x] Concurrent browser edit on a disjoint field → auto-merge
      notification
- [x] Concurrent browser edit on the same line → reopen with conflict
      markers
- [x] `:q!` without a change → "Edit cancelled"
- [ ] `t` opens the transition picker (action `transition`,
      `InputSpec::Picker`) → the options are loaded, pick with
      Enter → "X transitioned"
      → the user YAML was outdated (`custom_action: transition` instead
      of `id: transition`). Migrated, re-test.
- [x] `r` reload → fresh list
- [x] `f` fuzzy filter → typing filters, `enter` closes
- [ ] `/` text search → typing jumps, `n`/`N` next/prev
      → the user YAML had no `search` action. Added, re-test.
      → in tasks/trackings, `/` is an older, separate bug — its own task.
- [x] `q` opens the query menu, `Q` opens the query editor

## Jira ContentView — drill-down (phase 1)

- [x] `C` (navigate) drills into the comments → the list loads
- [ ] `e` edits a comment (`edit_full`) → "Comment updated"
      → works. Extended in phase 2: the edit action is hidden for
      comments by other authors (see below).
- [ ] `e` on a comment whose markup round-trips opens a `.md` buffer
      (header line says `Format: markdown`, `*bold*` shows as `**bold**`);
      saving it unchanged gives "No changes". One whose markup would not
      survive the round-trip (e.g. a literal `~~x~~`) opens a `.jira`
      buffer with the raw body instead.
- [ ] `a` (create) opens the editor (`create_comment`) → enter a body,
      `:wq` → the drill-down list refreshes, the new comment is visible
      → the user YAML was outdated (`type: create` without `id`).
      Migrated, re-test.
- [ ] The `create_comment` buffer is Markdown (`.md`): a body written as
      `## Titel` / `**fett**` / `1. eins` appears in Jira as a heading,
      bold text and a numbered list, not as literal asterisks.
- [x] `backspace` back to the issues
- [ ] `a` (navigate) drills into the attachments → read-only list, no
      edit action
- [ ] Mark an attachment, `o` → the file is downloaded to
      `$TMPDIR/not_yet_done/jira_attachments/<id>-<filename>` and
      launched via `xdg-open` (in the background, no TUI pause).
      Notification "opened &lt;filename&gt;". A second `o` on the same
      attachment opens it without re-downloading.

## Jira ContentView — `edit_with_comments` (phase 2)

`Shift+e` on an issue: opens the 3b header plus all comments in one
buffer (newest→oldest). Own comments are editable inline / deletable via
`del`; new comments through an `--- add ---` block. Comments by others
carry `[not yours]` in their header line and are refused on save;
conflicts end up in the banner reopen.

- [ ] `Shift+e` opens a buffer with the header and all comments in
      newest→oldest order
- [x] The header line of a comment by somebody else reads
      `--- @author <ts> [not yours] (id=…) ---`; own comments are unmarked.
      Same wording as the Taiga buffer. (Confirmed headless, same `EDITOR`
      trick as in the Taiga section below.)
- [ ] `E` (Markdown mode) on the same issue: the heading of a foreign
      comment keeps `[not yours]`, and saving an unrelated change does not
      lose it — the marker sits before the id, so it survives
      wiki→md→wiki.
- [ ] `o w` (`export_workspace`) / the `o p` preview of the same issue:
      `ticket.md` carries **no** marker — it is a read-only snapshot, not
      an editing buffer.
- [ ] Edit the body of an own comment → `:wq` → notification
      "X updated, comments: ~1" (or with `+`/`-`/`~` counts when there
      are several operations)
- [ ] Delete an own comment via `del` (or `delete`, case-insensitive,
      as the only non-blank line) → `:wq` → DELETE request,
      "comments: -1"
- [ ] `--- add ---` plus a body at the end → POST a new comment, the
      drill-down shows it afterwards
- [ ] Edit someone else's comment → banner reopen
      `# ─── COMMENTS CHANGED UPSTREAM ───` with one bullet per foreign
      edit attempt plus a restore from fresh
- [ ] Concurrent browser edit on a comment while the editor is open →
      banner reopen with re-rendered fresh comments plus the user edit
      as a banner bullet
- [ ] Header edit and own comment edit at the same time → both go
      through, one combined notification
- [ ] In the JiraCommentNode drill-down on a foreign comment: the edit
      action is not in the action bar (only own comments are editable)
- [ ] Reopen → the user accepts the foreign version (deletes their own
      edit, leaves fresh in place) → the next `:wq` goes through without
      a banner

## Schema validation (phase 1, strict)

`ActionDef` has `#[serde(deny_unknown_fields)]`; `validate()` runs at app
start on every YAML file recognised as a view config (has `tab` +
`adapter`). On error, `exit(1)` with a diagnostic.

- [ ] A `create` action without `id:` in the YAML → the app does not
      start, message "type='create' requires `id` (e.g. id:
      create_comment)"
- [ ] A `custom` action without `id:` in the YAML → the app does not
      start, message "type='custom' requires `id`"
- [ ] `navigate` without `navigate_to:` → the app does not start,
      message "type='navigate' requires `navigate_to`"
- [ ] Legacy fields (`edit:`, `custom_action:`, `query_template:`) in
      the YAML → the app does not start, serde error "unknown field"
- [ ] An adapter credential file (no `tab:`/`adapter:`) in the views
      directory → silently skipped (no app crash)

## Action bar / status bar

- [x] `e` (edit), `f` (fuzzy_filter), `/` (search), `q` (queries),
      `Q` (edit query), `Shift+e` (edit + comments) appear in the action
      bar. Read on the Jira tickets level, whose bar carried, in order:
      `f f` fuzzy filter, `/` search, `f s` free text, `E` edit +
      comments, `e e` edit (markdown), `y` clone, `x` script, `q m`
      queries, `Q` edit query, `f j` jump — all six the box names, plus
      the adapter's own `text_search`, `clone` and `script` actions,
      which belong there by the same type rule. The keys are chords in
      this config (`e e`, `f f`, `q m`), not the bare letters the box
      names; what decides
      placement is the action's type, never its key. Two conditions the
      reading depends on. The `f`, `e` and `q` which-key groups have to
      be unfolded (`collapse_in_bars: false`) or the bar keeps only the
      unprefixed hints and the rest turns into one status-bar entry per
      group. And `e c edit custom cells` stays in the status bar even
      with `e` unfolded: it is `type: custom` without `in_action_bar`,
      so unfolding a group never promotes anything — it only stops
      hiding what the type already placed.
- [x] `r` (reload), `c`/`a` (navigate), `t` (custom transition) appear
      in the status bar only
- [ ] On drill-down the hints change to the child-level config
      (comments: `e`/`a`/`f`; attachments: no edit actions)
      → `a` on the comments child now has `id: create_comment`,
      re-test. **Needs a live Jira**: the drill levels only exist under
      a real ticket row, and in the isolated copy the adapter never got
      one — the configured auth plugin returned nothing within its 120 s
      deadline on two attempts, so the tab stayed empty. The plugin's
      browser keeps its own session on disk and only asks a person when
      that has expired, so the way to unblock this is a single sign-on
      in the everyday TUI; the copy then finds the session valid and
      connects without a window.

### A folded which-key group lives in the status bar

`collapse_in_bars: true` trades every hint, saved-query favorite and script
shortcut under a prefix for one group entry — and that entry belongs in the
status bar on every level, because a chord prefix opens a popup and can never
light up. It used to be placed per level, wherever the folded keys happened to
live, so the systemd `a Action …` showed up on Services (where `kill` opens a
signal picker) and nowhere on Unit files.

- [x] systemd tab, **Services**: the status bar shows `a Action …` exactly
      once (counted, not eyeballed: one hit in the whole screen); the action
      bar carries only the level's own unfolded keys (`n s`, `n t`, `n f`,
      `q`, `Q`) — no `a`, no `a <letter>`.
- [x] systemd tab, **Unit files**: the same single `a Action …`, in the same
      status-bar run — this is the level that used to show nothing.
- [x] A group whose members are all activatable (`e` over the edit actions of
      a unit) gets its entry too, and gets it in the **status** bar: `e Edit …`
      stands next to `a Action …` on both levels, although its members would
      each be action-bar hints when unfolded (measured in the next box).
- [x] `o s` (shortcut overview) and the which-key popup still name every
      folded chord — the folding is a bar affordance only. Pressing `a` lists
      all eleven verbs with their keys, and the overview repeats them in its
      own column; neither drops one.
- [x] Set `collapse_in_bars: false` — for `e` and `a` only, so the untouched
      groups stay as a control in the same screen. The chords go back to their
      own bars: the edit actions of a unit file into the action bar
      (`e e edit drop-in`, `e f edit whole unit file`), the ten unit verbs into
      the status bar (`a s start` … `a j follow in a terminal`, eleven hints,
      the same set the popup listed). No `a Action …` and no `e Edit …` is left
      behind — zero hits each — while `t`, `c`, `f`, `z` and `o` keep their
      folded entry. The box named `e h` as the example key; on a unit file the
      edit actions are `e e` / `e f`, so the key is the level's, the behaviour
      is the one described.

### The status bar derives nav/fold hints from the claims

The status bar no longer enumerates `back`/`open`/paging/fold chords by
hand; it derives them from the same set of claims the dispatcher uses
(`ContentPane::build_claims`). Every nav/fold action that can currently
be triggered therefore appears in the bar automatically.

- [x] **Tasks / trackings tree**: the status bar shows `⌫ collapse`,
      `zm collapse all` and `zr expand all` — on the tasks tree at the root
      and still there two levels down, and on the trackings tree subtab. Read
      this box together with the one above: the shipped user config folds `z`,
      so by default the two chords are inside `z Fold …` and only `⌫ collapse`
      is spelt out. Measured with `collapse_in_bars: false` on the `z` group,
      which is the state this box describes.
- [x] On a grouped flat view, `cycle group` appears in addition: the flat
      trackings subtab shows `zg cycle group` and — being flat — none of the
      three tree entries, which is the claim gate doing its job in the other
      direction.
- [ ] On a tree view with a `tree_aggregate` column, `aggregate`. **Not
      measurable yet**: no configured view declares `tree_aggregate`. It is
      part of the adapterized trackings (cutover phase 2), and its own smoke
      is A2c further down — tick this one when that lands, not before.
- [x] **Paging**: `prev page`/`next page` appear only when there actually is
      a page in that direction (the gate now sits in the claim, no longer in
      the bar). Walked over a local SQLite view of 256 rows at
      `page_size: 100`: page 1 offers only `> next page`, page 2 offers both,
      page 3 only `< prev page`.
- [x] The footer counts what is on screen, not what was asked for. Same
      256-row level, last page: `Items 201–256 · Page 3`, not the
      `Items 201–300` it used to promise — the adapter reports no total
      here (`PageInfo.total: None`), so the rows in hand are the only truthful
      upper end. A full middle page still spans its whole window
      (`Items 101–200`), and a page past the end says `0 items`.
- [x] `open` appears only when the cursor row can be expanded or drilled
      into; `back` only after a drill-down. On a systemd unit-file row
      `↵/l open` stands in the bar and no `back`; pressing Enter drills into
      that unit's journal and the pair swaps to `⌫/h back` with no `open`,
      because a journal line leads nowhere; `⌫` swaps it back. A coupled
      split behaves differently on purpose — drilling a SQLite table into its
      rows pane drops `open` but shows no `back`, since the way out of a
      split is `w h` (focus the parent pane), not the drill stack.

### Active marking of the action-bar hints

The upper action bar marks every shortcut that is currently **active**
("armed") with the accent colour plus bold plus underline. Every
`ActionHint` carries its own `active` flag — the component no longer
knows any special cases.

How to read the marking without trusting the eye: capture the bar **with**
its escape codes and compare the attributes per hint. An unmarked hint has a
dim key and a muted label; a marked one turns accent, bold and underlined.
Every tick below was read that way, not from a screenshot.

- [x] **Jump**: press the configured `jump_mode` key → the `jump` hint turns
      accent + bold + underlined while the hop overlay is open, and falls back
      to the muted label after `Esc`. Measured on the tasks tree and on the
      trackings list. Note for whoever repeats this: the shipped config binds
      jump to `f j` and folds the `f` group, so by default there is no `jump`
      hint in the action bar at all to mark — the group entry sits in the
      status bar and cannot light up. Unfold `f` first.
- [x] **Track**: `s` on a task → `track` marked; `s` again → muted, with zero
      open trackings left in the copy's database. Two things that looked like
      failures and are not: `s` on a row whose task is not tracking **starts**
      one (it does not stop the running one elsewhere), so the hint correctly
      stays marked while any tracking is open; and ending a tracking behind
      the app's back (writing `ended_at` straight into the copy) plus `r`
      does **not** clear the marking — the flag follows the app's own
      tracking state, which no reload re-reads from foreign writes. Drive the
      toggle through the UI or the box measures nothing.
- [x] **Cut**: `a m` on a task → the `Mark for move` hint turns accent + bold + underlined, and a tab switch away and back leaves it muted again.
- [x] **Editor**: `e e` on a task → while the edit session is open the
      `edit` hint turns accent + bold + underlined, and `edit node` and
      `edit query` next to it stay muted — only the session's own hint
      lights up. Closing the editor leaves it muted again. Measured a
      second time on `Q` (`query_edit`), which reaches the same
      `ActiveSurface::Editor(label)` through the other half of the
      mapping. Two traps for whoever repeats this. The marked label is
      its own styled run and no longer carries the leading space of the
      muted one, so a filter written as `" edit"` silently drops exactly
      the case it is looking for — filter on `"edit"`. And the reading is
      worthless whenever the screen has scrolled (the capture then shows
      a stale bar that predates the keypress); check that the action bar
      is still where it belongs before believing any capture.
- [x] Rebinding test: `content.jump_mode` moved from the shipped `f j` to
      `J` in the copy's `tui.yaml` → the hint reads `J jump` instead of
      `f j jump`, arms on `J`, marks accent + bold + underlined while the
      overlay is open, and goes muted again on `Esc`. The identity is the
      configured key, nothing hardcoded.
- [x] **Link hop**: measured on the Tasks tree instead of Stoat (which
      needs a login), on two throwaway rows — one carrying a bare URL,
      one a markdown `[text](url)`. The armed key labels both: the bare
      URL's first character and the markdown link's _display text_ each
      get a bold black-on-green one-character label. Typing a label
      hands the URL — for the markdown form the target, not the visible
      text — to `navigation.link_opener` and the bar says
      `Opening <url>`. `Esc` clears the labels without opening
      anything, and on a pane whose rows carry no link at all the
      notice reads "No links on screen". Non-blocking is not a claim
      here but a reading: with an opener that sleeps 30 s the TUI
      answered the next keypress one second after the pick, and the
      opener's own log shows it still running for another 29. Two
      things to know before repeating this. The key is **not** `f` and
      there is no default at all — link hop is opt-in, and only the
      Stoat messages pane binds it today; everywhere else it has to be
      asked for, either on a child level or globally as
      `keybindings.content.link_hop`. A **view** level cannot ask for
      it: `ViewDef` has no `keybindings:` field, and in a tree the
      per-level overrides are read off the cursor-depth child, so depth
      0 always falls through to the global map. And link hop files no
      action-bar hint by design, so there is nothing here to see light
      up — this box rides along in this section only because the key
      belongs to it.

## EditSession — Jira (refactor phase 7)

- [x] Edit an issue via `e` → see the 3b layout, change any field,
      `:wq` → the app stays responsive during the save (Jira is slow,
      easy to observe), notification "X updated"
- [x] During the save (a 5–30 s window) press `e` again → notification
      "Saving previous edit, please wait…"
- [x] Edit an issue, delete the summary → `:wq` → error banner
      ("Summary is required") in the reopen
- [x] Edit an issue, change a **different** field in the browser, `:wq`
      locally → auto-merge: no reopen, notification "X updated
      (auto-merged with upstream changes)". Disjoint body lines (line 1
      local, line 5 upstream) also go through automatically.
- [x] Edit an issue, change **the same line** differently in the
      browser, `:wq` locally → reopen with a banner plus git-style
      markers (`<<<<<<< ours`, `=======`, `>>>>>>> theirs`) exactly on
      the conflicting line. Resolve by deleting one side plus the
      markers, save → "X updated"
- [x] Leave the markers in place in the reopen and `:wq` → error banner
      "unresolved conflict marker — keep one side and remove the
      markers"
- [x] Edit an issue, `:q!` without a change → notification "Edit
      cancelled"
- [x] Create a comment (`C` drills into the comments, `a` =
      ContentChildCreate) → the drill-down list refreshes

## EditSession — tasks

- [x] `n` add-task in the tree subview → the parent is inherited
- [x] `n` add-task in the list subview → no parent
- [x] `e` edit-task → change the tracking toggle in the form, save →
      active_trackings is updated, the action bar reflects it
- [x] `r` restructure → edit the subtree, several `:w` while the editor
      is open → live_apply runs, the IDs are recognised correctly (no
      double insert)
- [x] Restructure with a parse error → the query_error bar shows the
      error, it disappears on the next successful save
- [x] Edit the notes (`o`) → saves; save with an empty buffer → the file
      is deleted (re-test after the fix: TaskNotesSession::new used to
      create a 0-byte file, so the empty save matched the empty template
      and triggered cancel detection instead of commit→delete)

## Editor templates (tasks, `a t`)

Needs `templates: { menu_key: 'a t' }` on the `a a` action in `tasks.yaml`.

- [x] `a t` in the tree view → the template menu opens, empty on first use
      Finding: the menu title says "Queries", not "Templates".
- [ ] Type `todo` + enter → the editor opens with the plain add buffer
      (`# parent:`, empty `tags:`); fill in `tags: todo`, save → template stored under
      `<data>/…/templates/add/todo.md`, menu lists it
      (not run yet: `todo` was written as a file, not through the menu)
- [x] `a t`, enter on `todo` → editor with the template, `parent:` set to
      the selected task; type a title, save → child created with tag `todo`
- [x] Same, but save without typing → nothing created
- [x] `tags:` naming an unknown tag → the editor reopens with the error,
      nothing created
      Finding: fixing the cause elsewhere (e.g. creating the tag) and saving
      the reopened buffer unchanged answers "No changes" and drops the typed
      task.
- [x] `ctrl+s` on `todo`, press `a o` → the menu shows `[a o]`; `a o` on a
      task creates under it with the template, like enter in the menu
- [x] `a o` colliding with an existing key → rejected
      Finding: the conflict dialog lists `a a — add task` three times.
- [x] `ctrl+u` duplicates, `ctrl+e` edits, `ctrl+d` deletes (its chord goes
      with it: `a o` no longer fires)
- [x] Flat list with `templates:` on its `a a` → `a t` / `a o` open the
      template with `# parent:` (top level)

## EditSession — trackings

- [x] Create a tracking script → it is placed under
      `<data>/not_yet_done/scripts/trackings/tracking_entry/` with `chmod 755`
- [x] Run a script (background / capture / interactive) → each mode
      works; with capture, an output editor opens (read-only)
- [x] Edit the tracking query filter via the query menu → live apply on
      `:w`, save with a name → the favorite-shortcut prompt appears

## `:script` fuzzy menu (trackings + tasks + content)

- [x] Trackings tab: `x` opens the menu with the scripts under
      `<data>/not_yet_done/scripts/trackings/tracking_entry/` (the pool is
      keyed by node type, not by tab — the title says
      `✦ Scripts · trackings · tracking:entry`); `X` is no longer bound
      (removed)
- [x] Enter on an existing script → runs it (the JSON argument contains
      `tracking_ids` + `filter_min_date` + `filter_max_date` as before)
- [x] Type a name with no match + Enter → opens an editor on a new script
      under the matching scripts directory
- [x] The new-script template follows the scope of the level: on a
      `scope: filtered_set` level (Trackings) the editor opens on the batch
      scaffold (`tracking_ids` + the date bounds), on a `scope: table` level
      (a SQLite table's rows) on the table scaffold (`rows` / `query` /
      `selected_index` / `selected_field`), and a `script_template:` set on
      the level itself still beats both. Discarding with `:q!` writes no
      file. The fallbacks are `script.batch_template` /
      `script.table_template` in `tui.yaml`, both defaulted in code, so a
      config that never heard of them gets the right scaffold anyway.
- [x] `+name` as input + Enter → forces CreateNew even when `name`
      matches an existing script (the editor then holds the template, not
      the file — saving overwrites)
- [x] Ctrl+E → opens the selected script in the editor
- [x] Ctrl+D → deletes the selected script (with a notification)
- [x] Tasks tab: each subview has its **own** pool, keyed by its node
      type — the tree subview uses `<data>/not_yet_done/scripts/tasks/task_item/`
      and the list subview `<data>/not_yet_done/scripts/tasks/task_flat/`.
      The titles are `✦ Scripts · tasks · task:item` and
      `✦ Scripts · tasks · task:flat`.
- [x] Tasks tab, `x` without a selection → notification "No row
      selected", the menu does not open. (An empty pane means no node to
      seed the menu with — before the fuzzy fix the row lookup fell back
      to the first unfiltered row and the menu opened for it.)
- [x] Tasks tab, running a script → the JSON argument is the generic node
      shape `{"node": {…}}` with the keys `ref`, `id`, `label`,
      `node_type`, `tab`, `instance` and `fields`. There is no
      `parent_id`; `ancestors` lives in `fields` as a JSON-encoded
      **string** holding a list of objects with `id` and `description`,
      root→parent and excluding self. A root task has an empty
      `ancestors` list.
- [x] Tasks tab, `:script` (cmdline) → the same menu as `x`.
- [x] Tasks tree, cursor on a task in a deep path (e.g.
      `Work/Clients/acme/Tickets/#42 - …`): `ancestors` contains exactly
      the 4 parents in root→parent order.
- [ ] Tasks tab, a script in `# mode: commands` emits
      `focus-node Taiga:items /ref|<slug>#<n>` → the tab switches to
      Taiga, the cursor parks on the ticket (the reverse direction of
      the `goto_task.py` flow).
- [x] `:script` in a content tab with a selected node → menu with the
      scripts under `<data>/not_yet_done/scripts/<tab>/<node-type-path>/`;
      running one delivers a JSON object with a `node` key holding
      `ref`, `id`, `label`, `node_type`, `tab`, `instance` and `fields`
      (`label` = the display label of the row, e.g. the task
      description)
- [ ] Taiga `items` view with mixed node types (issue + userstory + task + epic): the script menu shows **the same** list regardless of the
      selected node — path `scripts/taiga/taiga_item/`. The JSON
      `node.node_type` still carries the item type (`taiga_issue` /
      `taiga_userstory` / …)
- [ ] Drill down into a ChildDef (e.g. `taiga:item` → `taiga:comment`):
      the script menu now shows the scripts from
      `scripts/taiga/taiga_item/taiga_comment/`, and the JSON contains
      the fields of the selected comment
- [x] A per-view `actions: - {name: script, key: x, type: script}` in a
      view YAML → pressing `x` triggers the menu; without that entry,
      `x` does nothing (no global default on content tabs)
- [x] **Batch scope (`scope: filtered_set`)** — trackings, flat
      `trackings` view (`x` with `scope: filtered_set`): running a
      script delivers JSON with the keys `tracking_ids`,
      `filter_min_date` and `filter_max_date` (NOT a `node` key) —
      exactly the legacy shape expected by `daily_report.py` /
      `hours_report.py` / `equalize_trackings.py`; the migrated scripts
      under `<data>/not_yet_done/scripts/trackings/tracking_entry/` run
      unchanged.
- [x] Batch scope, `tracking_ids` follows what is visible: without a
      fuzzy filter = all rows of the active query; with a fuzzy filter
      (`f`) = exactly the matching set — also after enter has closed the
      input box and left the filter standing; a filter that matches
      nothing yields an empty list.
- [x] Batch scope, date bounds: with the active query
      `started_at gt last month` → `filter_min_date` is the resolved
      start of the month (RFC3339, rendered in UTC — a local midnight
      shows as the previous day's 22:00/23:00), `filter_max_date` is
      `null` (no upper bound).
- [x] An interactive script with a `{json_file}` placeholder in
      `interactive_command` → served by both paths (trackings +
      content); the old `{tracking_json_file}` has been renamed, so
      tui.yaml needs a one-time adjustment
- [ ] Taiga `items` view, cursor on a ticket with a `ref` like
      `acme#42`, `:script` → run `goto_task.py` → the TUI jumps to the
      **adapter** tab "Tasks" (NOT the legacy tasks tab) and
      expands/parks on the task at the path
      `/work/.../<slug>/tickets/<…42…>`. The script emits exactly one
      `tree-find "Tasks" id:<uuid>`.
- [ ] Taiga `items` view, auto-create path: cursor on a ticket whose
      local task does NOT exist yet (e.g. a new ticket number).
      `:script` → `goto_task.py`:
  - The script calls `task add` via the CLI, creates
    `#<n> - <subject>` under the `tickets` parent and then re-resolves
    its `id`.
  - `tree-find` forces a fresh reload of the adapter tab **before**
    searching → the task just created is immediately visible (parity
    with the old `reload-tasks`), and the cursor parks on it.
  - Running it again is idempotent (the task then already exists → just
    jump+focus). The tree shows NO duplicates.
  - If the parent path (`/work/.../<slug>/tickets`) does not exist at
    all: a modal error from the script (stderr).
- [x] `:tree-find` directly (without a script): `:tree-find "Tasks"
<text>` (a description substring) jumps to tasks and parks on the
      first match; `n`/`N` cycle through the others (the status bar
      counts them, e.g. `n/N Tree find "…": 2/4`). The same command
      with `id:<uuid>` instead of the text parks exactly on that node.
      A modal error for an unknown tab/view ("… is not a content tab"),
      and one pointing at `:focus-node` when the active view is not a
      tree.
- [x] Both refusals leave you where you were. From the Trackings tab,
      `:tree-find Tasks:nosuch x` ("unknown view 'nosuch'") and
      `:tree-find Tasks:list x` ("the active view isn't a tree") show their
      modal over Trackings, and Tasks is still on its `tasks` subtab
      afterwards, not turned to `list`. `:tree-find Tasks:tasks <text>` from
      the same place still switches and finds. Until 2026-09-23 the tab
      switched first and the flat subtab was set before the tree check
      refused it.

## `:query apply` — saved-query activation via cmdline

Saved queries come from the adapter's store, not from the view YAML —
`q m` on Trackings creates one (`+name` + Enter opens the body in an
editor). A login-free pair named `probeone` and `probe two words` is
enough for the whole block.

- [x] On a content tab with at least one saved query, `:query apply
<name>` (without `-t`) → the named query becomes active in the
      current view and the rows are reloaded. The action bar does not say
      `Filter: <name>`; it appends `│ <name>` after the last action hint.
- [x] `:query apply probe two words` with whitespace in the name → the
      whole remainder after the subcommand is the name (compared
      case-insensitively), so the spaces stay part of it.
- [x] `:query apply -t Trackings:condensed probeone` from the Tasks tab →
      switches to the Trackings tab AND to its `condensed` subview, then
      activates the query and reloads. Works for a view that has never
      been opened in this session.
- [x] `:query apply -t Stunden:nonexistent foo` → modal error
      ":query apply — unknown view 'nonexistent' for tab 'Stunden'
      (available: databases, tables, views)". The view is checked before
      the tab is switched, so a wrong view name leaves you where you
      started. Measured 2026-09-23: `:query apply -t Tasks:nosuch foo` from
      the Trackings tab shows the modal over Trackings; with a valid view
      (`Tasks:list`) the tab still switches. Until then the switch came
      first, and the complaint was read on a tab nobody had reached.
- [x] `:query apply unknown-name` → modal error ":query apply — no saved
      query named 'unknown-name' (available: probe two words, probeone)".
- [x] An unknown tab in `-t` → modal error ":query apply — 'Nonsense' is
      not a content tab". (Every tab is a content tab now, tasks and
      trackings included, so this is the only way to reach that message.)
- [x] Command chain from a `# mode: commands` script (writes
      `$NYD_OUTPUT_FILE` as `{"commands": [...]}`):
      `query apply -t <Tab>:<view> <q>` followed by
      `focus-node -i <Tab>:<view> /<col>|<pattern>` → the saved query is
      already active at the `focus-node` step and the cursor parks on the
      row. Measured on Trackings with a saved `probeone` and a script
      under `scripts/trackings/tracking_entry/`: the chain switches to
      `condensed`, the action bar gains `│ probeone`, and the cursor sits
      on the matched row inside its day group. Two defects had to go
      first. `:focus-node` switched into a sub-view it had never loaded
      and dropped the `load_needed` signal, so the match ran against zero
      rows and answered `unknown column '<col>' (available: id, label)` —
      a statement about the empty list, not about the path. It now queues
      the path on the pane and fires it once the rows land (the same seam
      `:tree-find` uses), which also covers the reload the preceding
      `query apply` still has in flight. And a match that no visible row
      carries counted as success; it is a `NotVisible` error now. Group
      headers are no trap: the grouped build's `filtered_indices` maps
      display row → item, so parking by display row is correct — verified
      against a row three group headers deep.
- [x] `:query` without a subcommand → modal error ":query expects a
      subcommand (apply | edit | new | delete)". `:query foo` → ":query —
      unknown subcommand 'foo' (apply | edit | new | delete)".

## `:query edit/new/delete` — saved-query body management

Measured on **Trackings** and on the SQLite tab, with the copy's
`editors.default` switched to `builtin: true` so the editor opens inside the
TUI. Trackings is a full saved-query store since the local adapters joined the
seam, so none of this needs a Jira or Taiga login any more.

- [x] `:query new <name>` on a tab whose adapter has a store → the editor
      opens on an **empty** buffer titled
      `new query: <name> — :wq save and close · :q! discard`. Write a body,
      `:wq` → notification `Saved query '<name>'`, the file appears as
      `<XDG_DATA_HOME>/not_yet_done/<adapter>/<instance>/queries/<name>.yaml`
      (the suffix is `adapter.query_body_suffix()`, `.yaml` here, `.jql` on
      Jira), and the `q m` menu lists it without a restart.
- [x] Immediately afterwards, `:query new <name>` again → modal error
      `:query new — '<name>' already exists (saved, use :query edit to modify)`,
      no editor. The message names the **kind**: saved and extended queries
      share one namespace, so `existing_query_kind` asks both stores and the
      answer says which one holds the name.
- [x] `:query edit <name>` → the editor opens with the stored body, titled
      `edit query: <name> — …`. Change it, `:wq` → the same
      `Saved query '<name>'` notification, the file on disk carries the new
      body.
- [x] `:query edit unknown` → modal error `:query edit — no saved query named
'unknown' (use :query new to create)`.
- [x] `:query delete <name>` → the body file **and** the `query_shortcut` row
      are gone, notification `Deleted saved query '<name>'`, the action bar
      loses its `│ <name> [<key>]` marker, and the `q m` menu no longer lists
      it.
- [x] `:query delete unknown` → no modal, still idempotent, and since the fix
      the notification tells the truth: `No saved query named 'unknown'`,
      against `Deleted saved query '<name>'` for one that really was there. It
      used to report the deletion either way, because `delete_content_query`
      fires the store call as `let _ = store.delete(…)` and the caller notified
      unconditionally. The removal itself still runs in both branches — a
      shortcut row can outlive the body it points at, and clearing that row is
      worth doing whether or not a body was found.
- [x] There is no "not on a content tab" error any more, and this box used to
      expect one. `Tab` has a single variant, so
      `current_content_view_index_or_modal` destructures it irrefutably; its
      only refusal is a tab whose slot is `ContentSlot::Broken`, answered as
      `:query <sub> — tab '<name>' is in an error state: <first error>`. On the
      Trackings tab all three subcommands do their ordinary work — which is how
      every box above was measured.
- [x] On an adapter without `saved_query_store()` (measured on the SQLite tab,
      which has none; Postgres, Mail, Stoat and Workflow are in the same
      position) → all three subcommands now answer
      `:query <sub> — adapter 'sqlite' has no saved-query store`. `delete` used
      to disagree with its siblings: it took the other path, skipped the absent
      store in an `if let Some`, and reported `Deleted saved query '<name>'` on
      a tab that cannot hold queries at all.
- [x] The `q m` list is **not** re-read per invocation, as this box used to
      claim. It is `reload_content_saved_queries` (`app/mod.rs:12071`) that
      refills it, and that runs when the view is wired and after
      save/delete/rename/shortcut — not on opening the menu. Measured both
      ways: a query file placed into the store directory from outside stays
      invisible however often the menu is opened, and a `:query delete` of a
      name that does not even exist is enough of an event to make it appear.
      For queries the TUI creates itself the promise holds, because creating
      one is such an event.

## `:query apply` — variables + popup

Measured on **Trackings**, not Taiga. `${name}` / `${name:default}` lives in
the shared `not-yet-done-content/src/query_vars.rs`; an adapter opts into it
with two four-line methods (`query_variables`, `render_query`). Jira and
Taiga had them, the local adapters (Tasks, Trackings) got them in the same
piece of work — which makes the whole chain measurable without a login and
parameterises trackings queries on the way. The queries used below are of the
shape `[started_at, gt, "${from:<date>}"]`.

- [x] Saved query with a defaulted variable (`${from:<date>}`) behind a
      shortcut key (bound with `ctrl+s` in the `q m` menu — `1` is
      refused as a conflict with the tab switch, `f5` takes it): the key
      opens the popup with the `from` field pre-filled from the YAML
      default, and it does so right after binding, without a restart.
      Enter → reload with that value. Esc → no reload, the popup closes,
      the rows and the bar marker stay as they were.
- [x] Same query, the value changed in the field → reload with the new
      value (measured as a narrower day window on the grouped list). The
      action bar carries the active query as `│ <name>`, and once a
      shortcut is bound as `│ <name> [f5]` — not `Filter: <name>`, as
      this box used to claim. Enter and Ctrl+Enter both submit; the
      form's own hint line advertises `[ Ctrl+↵ → Apply ]`.
- [x] Query with `${from}` (no default, therefore required): the label
      reads `from (required)` and the field is empty. Submitting it empty
      keeps the popup open and puts the inline error `⚠ This field is
required` where the submit hint was — the form driver's own
      wording, not `'from' is required`. A value plus Enter → reload.
- [x] `Apply` from the `q m` query menu on a query with variables → the
      same popup and the same behaviour as the shortcut; both are
      `force_popup` entry points, so the popup appears even when every
      variable has a default. It is pre-filled from the query's own
      defaults, not from the values used the last time it ran.
- [x] `:query apply --var from=<date> -t Trackings:trackings <name>` → no
      popup, a direct reload bound to that value. Suitable for scripts.
- [x] Two `--var` arguments on a query with two variables → both are
      bound, and neither has to precede `-t`:
      `--var until=<date> -t Trackings:trackings --var from=<date> <name>`
      binds both. `parse_query_apply_args` loops over the leading flags
      in any order and takes the remainder as the query name.
- [x] `:query apply -t Trackings:trackings <name>` without `--var` on a
      query whose variables all carry defaults → no popup, reload with
      the defaults.
- [x] The same command on a query with one required variable and no
      `--var` for it → the popup opens: `needs_popup` also fires when a
      variable without a default is unbound.
- [x] `--var` without a `k=v` pair → modal error, and the two spellings
      differ: `--var oops` → `:query apply — --var expects k=v`, while
      `--var=oops` → `:query apply — --var key is empty` (the `=` stays
      in the token, so the key parses as empty rather than the pair as
      missing).
- [x] Saved query without `${...}` → unchanged: no popup, direct reload.
- [x] While the popup is open it swallows the keys that would otherwise
      act on the tab: `2` and `q` land in the text field as characters
      instead of switching tab and opening which-key, `f10` does nothing,
      and only Esc closes it — without a reload.

## EditSession — query menu (all three tabs)

- [x] Tasks tab: create a new filter, save → DB persist + favorite
      prompt
- [x] Trackings tab: edit an existing filter → no prompt
- [x] ContentView: edit a query with and without save_name

## EditSession — editor paths

- [x] Launch mode (the user default): a kitty split opens, `:wq` closes
      the split, the app is responsive
- [x] Inline mode (`editor.inline: true` in tui.yaml): the TUI pauses,
      the editor gets the terminal, resume after `:wq` — still works as
      before (sync await, may block with a slow backend)

## Tasks/trackings — `/` text search

- [ ] Tasks tab: `/` opens the search bar in the action bar (`/ ` +
      cursor + a "type to search…" placeholder)
- [ ] Typing narrows the selection to the first match. The row jumps to
      the first hit automatically
- [ ] `n`/`N` jump to the next/previous match
- [ ] `enter` closes the search bar, the selection stays on the hit
- [ ] `esc` with an empty query closes the bar; with a non-empty query →
      clear first, then close (two `esc`)
- [ ] Trackings tab: the same behaviour

## Jira — free-text search (`s`)

- [ ] Jira tab, root level: `s` opens the action bar with the prompt
      `? ` and the placeholder configured in `jira.yaml` (`Jira-Suche`,
      no `[n/m]` counter)
- [ ] Typing does nothing locally (no filter, no selection jumps — the
      input only goes out on submit)
- [ ] Plain-text input + `enter` → the active query becomes
      `text ~ "<input>"` (no `ORDER BY`, `{key_or}` stays empty); the
      reload runs and the query name is cleared (an anonymous query).
      The hits are sorted by Lucene score (best match first), not by
      date
- [ ] Input in issue-key form (`ABC-123`) + `enter` → the query becomes
      `issuekey = "ABC-123" OR text ~ "ABC-123"`; that ticket shows up
      in the result
- [ ] `esc` with an empty query closes the bar; with a non-empty query →
      clear first, then close
- [ ] Input containing `"`/`\` characters → the JQL stays valid (escaped
      via `\"` / `\\`); the search runs without a 400
- [ ] Prompt override: when `prompt:` is removed from the YAML, the
      placeholder falls back to `free-text search…`
- [ ] `q` (query menu) and `Q` (query editor) still work — `s` must not
      take anything away from the other search paths
- [ ] **Bug regression**: pressing `s` in a content tab no longer
      triggers a tracking toggle (before: the last tracking from
      trackings was started)

## Jira — toggle watch (`w`)

- [ ] Press `w` on an unwatched issue → the status bar shows
      `<KEY>: watching`; after a short reload the ticket shows up in the
      saved query "Watched Tickets" (`ctrl+w`)
- [ ] Press `w` on a watched issue → the status bar shows
      `<KEY>: no longer watching`; after the reload the ticket has
      disappeared from the `ctrl+w` view
- [ ] Error case (e.g. auth status not ok / issue unreachable) → the
      status bar shows `Action failed: …`, no crash, the view stays put

## Jira — saved queries (ctrl shortcuts)

The bodies live under
`<XDG_DATA_HOME>/not_yet_done/jira/<instance>/queries/<name>.yaml`, the
shortcuts in the DB table `query_shortcut` (scope
`jira:<instance>:tickets`).

- [ ] `ctrl+i` loads "My Tickets" (`assignee = currentUser()`)
- [ ] `ctrl+w` loads "Watched Tickets" (`watcher = currentUser()`) —
      must NOT collide with the `w` toggle-watch
- [ ] `ctrl+m` loads "Mentioned In" — must NOT be interpreted as `enter`
      (the kitty protocol is required, otherwise it collides with the
      selection action)
- [ ] The `q` menu lists exactly the bodies from the adapter's queries
      directory (no YAML `saved:` leftovers any more). The action bar
      shows the shortcuts on the saved query — `My Tickets [ctrl+i]`
      etc.
- [ ] `:query delete <name>` deletes the body **and** the shortcut row;
      after an app restart both are gone.

## Jira — labels / assignee / mentions in the edit template

- [ ] `e` on an issue: the editable section now shows `summary:`,
      `labels:` (CSV with `ll-…` slugs), `assignee:` (a `uu-…` slug or
      empty)
- [ ] At the end of the template there is a block headed
      `#### CACHE / available labels & users (do not edit) ####` with
      the slugs from the cache
- [ ] Add/remove a label via its `ll-…` slug → saves correctly (the list
      is replaced, not appended to)
- [ ] Change the assignee via a `uu-…` slug → saves; an empty value
      un-assigns the issue
- [ ] An unknown `ll-foo` or `uu-foo` → reopen with a banner error
      ("unknown label slug …" / "unknown user slug …")
- [ ] `Shift+E` (`edit_with_comments`): in every comment body,
      `[~JDOE1]` is displayed as `@uu-jane-doe`
- [ ] Save a comment unchanged → no change event (a clean round trip, no
      update sent to Jira)
- [ ] Write a `@uu-…` in an `--- add ---` block → it arrives at Jira as
      a `[~KEY]` mention
- [ ] An unknown `@uu-…` in a comment → reopen with a banner error
- [ ] Colliding slugs (two labels normalising to the same value) get a
      `-2`, `-3` suffix; deterministic across restarts

## Jira — merge-only user/label cache (issue-based)

Background: the old bulk pull (`/rest/api/2/user/search?username=.`) is
broken — the server caps at 100 hits without saying so. Instead the
cache is now fed purely from issues that were actually loaded (assignee,
reporter, creator, comment authors and labels) and is strictly additive:
whatever is in it stays in it; existing entries only get their
`display_name` updated on a re-merge.

- [ ] First app start after the update: stderr shows, once, a line of
      the form "cleaned up N orphan jira_user and M orphan jira_label
      row(s) from previous schema" (legacy rows from the old `run_sync`
      path with a different connection_id)
- [ ] Second start: the message does **not** come again (nothing left to
      clean up)
- [ ] Open an issue with a known reporter/creator who was not in the
      CACHE list so far → the CACHE section at the end of the buffer now
      lists them with a `uu-…` slug
- [ ] DB inspection: after opening the issue, the reporter/creator is a
      row in `jira_user` (the same `connection_id` as the existing
      entries — a UUID v5 derived from the Jira URL)
- [ ] An issue with a comment author who was not in the cache so far →
      the author shows up as a `uu-…` slug in the CACHE section, and
      their `[~KEY]` is resolved to `@uu-…` in the comment body
- [ ] A user is renamed in Jira → after re-opening an issue in which
      they appear: the `display_name` is updated in the cache (in the DB
      and in the CACHE section); the `username` stays stable
- [ ] A user is deactivated in Jira → they stay in the cache
      (merge-only, nothing is ever deleted); slugs in old comments keep
      working
- [ ] App restart → the cache is hydrated from the DB; the CACHE section
      is filled right at the first issue open (no bulk API call needed
      any more — no "loading" state)
- [ ] A `[~KEY]` in a comment whose KEY is not in the cache yet:
      `Shift+e` resolves the KEY via `/rest/api/2/user?username=KEY`,
      merges it into the cache + DB and renders a `@uu-…` slug in that
      comment
- [ ] `[~UNKNOWN]` (a KEY that does not exist in Jira either) → the
      lookup errors, the KEY stays verbatim as `[~UNKNOWN]` in the
      render (no crash)
- [ ] CLI export `nyd content list jira:user` → an API call, and the
      result is additionally merged into the cache + DB (the next
      session finds the users there)
- [ ] An old YAML with a `cache:` block (`preload`, `label_ttl`,
      `user_ttl`) → the app starts without a validation error and the
      block is silently ignored (the fields are dead)

## Sort-hint mode (phase 6)

The default keybinding is `S`. Two phases, both rendering the overlay
directly in the table headers (no action-bar overlay). Column widths
stay stable across all phases.

- [ ] Tasks: `S` activates sort mode. In the sortable headers a label
      letter (`a`, `b`, `c`, …) appears at position 0, overwriting the
      first characters of the original header (e.g. `Status` →
      `atatus`, `Pri` → `bri`, `Task` → `cask`). Non-sortable columns
      (e.g. `Tr`, `N`) are dimmed.
- [ ] Tasks: columns that are already sorted keep their sort arrow next
      to the label when `S` is pressed (`Status ▲` → `atatus ▲`); the
      column width does not change when entering sort mode.
- [ ] Tasks: pressing a label letter switches to phase 2. Above the
      chosen header, the overlay `(d)esc/(a)sc/(c)lear` appears (in the
      accent colour). The header underneath keeps its original width —
      other columns do **not** shift, and the overlay may visually cover
      adjacent dimmed headers.
- [ ] Tasks: `a` (asc) / `d` (desc) / `c` (clear) perform the action.
      The sorted column then shows `▲` or `▼` next to the original
      header.
- [ ] Tasks: multi-column sorting is additive. After sorting by the
      `Status` column, pressing `S` → `Pri` → `a` applies **both** sorts.
      Both columns show an arrow with an index subscript (`Status ▲₁`,
      `Pri ▲₂`).
- [ ] Tasks: `c` on one of the sorted columns removes only that one sort
      level from the stack; the remaining sorts stay active.
- [ ] Tasks: the sort persists across a restart (`settings` table, key
      `tasks.sort`); the arrow is still visible after the restart.
- [ ] Tasks: in tree mode the sibling order stays consistent with the
      chosen sort column.
- [ ] Jira ContentView: `S` shows labels in the adapter headers (the
      sortable fields come from the YAML); a pick plus a direction
      triggers a reload with the new sort.
- [ ] Jira/Taiga ContentView: the sort persists per `query_scope` across
      a restart (in the dedicated `jira_view_sort_state` /
      `taiga_view_sort_state` tables in the adapter DB).
- [ ] `Esc` in either phase closes the mode without a change; the
      headers return to their original rendering.
- [ ] Switching tabs while sort mode is active → the mode closes
      automatically.
- [ ] Trackings (the native tab): `S` shows **no** sort hint in the
      status bar (the native trackings tab is deliberately excluded).

## Trackings — group order (`o`) + item sort (`S`)

Adapter tab "Trackings" on the grouped flat view (`key: a`, default
`group_by: started/day/desc`).

- [ ] The status bar shows `o order ↓` (descending = newest days
      first). Press `o` → the day groups flip to oldest-first, the
      indicator becomes `o order ↑`. Press `o` again → back. The
      **order of the entries within** a day does **not** change.
- [ ] `o` leaves the bucket granularity untouched: switch to week with
      `zg` first, then `o` → it flips the week order but stays on
      `week` (it does not fall back to day).
- [ ] Grouping set to "No grouping" via the `zg`/`u` menu → `o` is a
      no-op (no `order` hint in the bar, nothing happens).
- [ ] `S` opens the sort picker; **all** data columns are selectable
      (Active/Task/Task path/Started/Ended/Duration), not just a subset.
      Column `Duration` + `asc` → the entries **within each day group**
      are shortest-first, numerically correct (90 s before 600 s, not
      lexicographically "600" before "90"). The footer shows the active
      sort.
- [ ] `S` → `Started` + `desc` → the entries per group are in
      chronological order (date sorting, not string sorting). Running
      entries (`ended` = "running") sort to the end when sorting by
      `Ended`.
- [ ] `o` and `S` are orthogonal: first `S` duration asc, then `o` →
      the day groups flip, the duration sorting **within** them stays.

## Auth — explicit invalidation (phase 5)

- [ ] Cmdline `:invalidate-session` on a content tab: the status bar
      reports "Session invalidated, re-authenticating…", the
      `auth_session` row for the connection is gone, the next list call
      triggers a re-auth (the cookie script runs / the JWT is fetched
      again), and the list loads through.
- [ ] Cmdline `:invalidate-credentials` on a content tab with a
      `prompt` provider (Taiga): the status bar reports "Credentials
      invalidated, re-authenticating…", the resolver caches and the
      prompt cache are empty, and the credentials popup appears again.
- [ ] Cmdline `:invalidate-session` on a non-content tab
      (tasks/trackings) → modal "… only works on a content tab", no
      action.
- [ ] The YAML action `type: invalidate_session` with a keybinding
      fires identically to the cmdline variant. Tip:
      `- { name: forget session, key: I, type: invalidate_session }` in
      `views[].actions`.

## Taiga — notifications subtab (#149–#152)

Precondition: `~/.config/not_yet_done/views/taiga.yaml` contains the
`notifications` view (`node_type: taiga:notification`, `key: n`, with
actions including `mark as read` and `open ticket`).

- [ ] On the Taiga tab: `n` switches to the notifications subtab and the
      list loads; the columns Read/Event/Ref/Project/Actor/Created/
      Subject are visible; the default sort has two levels, read asc and
      created desc — all unread ones appear as a block at the top
      (newest first within the block), with the read block below it in
      the same date order. `i` switches back to the items view.
- [ ] When the list fails (e.g. an expired JWT), a red banner
      "Fetch failed: …" appears at the top of the content area instead
      of a wordlessly empty table (regression guard: `fetch_error` used
      not to be rendered anywhere).
- [ ] The pagination footer shows the total count, and paging via
      Next/Prev works (provided there is more than one default page).
- [ ] Sort-hint mode (`S`) shows the notification sort columns (created,
      event, project, actor, read, subject); switching asc/desc sorts
      in place without a reload.
- [ ] `m` on an unread row → the status bar shows "Notification #X
      marked as read", the view reloads, the Read value of that row
      switches to read; another `m` on an already-read row →
      "Action `mark_as_read` not exposed by node" (or similar; no API
      call).
- [ ] `e` (open ticket) on a notification → the edit editor opens for
      the **linked** ticket (not for the notification); saving acts on
      the ticket; closing returns to the notifications list.
- [ ] `e` on a notification with an unknown `content_type` (e.g.
      `wiki_page`) → a notification saying the `target_id` is empty (the
      action is a no-op rather than a crash).
- [ ] `:invalidate-session` on the notifications subtab fires
      identically to the items subtab; the next list loads through after
      the re-auth.

## Postgres adapter — phase A (databases only)

Precondition: `~/.config/not_yet_done/views/postgres.yaml` from the repo
(which defines the Postgres tab with the databases subtab) plus a
hand-maintained `~/.config/not_yet_done/views/postgres-adapter.yaml`
with a transport block and a postgres block. Example skeleton:

```yaml
# Optional: hard deadline for each postgres call. On timeout, the
# session + transport are torn down and the next call reconnects
# lazily. Omit for libpq-style "wait forever".
query_timeout_secs: 7

transport:
  mode: ssh_tunnel # or: direct
  # `ssh` is a list of hops. The first entry connects via local TCP;
  # every subsequent entry runs a fresh SSH handshake over a
  # direct-tcpip channel of the previous hop, so its `host:port` is
  # resolved by the predecessor (e.g. `localhost:2222` on hop #2 means
  # localhost relative to hop #1). The **last** hop opens the
  # direct-tcpip channel to `target`.
  ssh:
    - host: bastion.example.invalid
      port: 22
      user: alice
      auth:
        kind: public_key # or: password | agent
        identity: ~/.ssh/id_ed25519
        passphrase: # optional, only if key is encrypted
          type: command
          script: pass ssh/bastion-key
    # Optional second hop (DBeaver-style jump server). Drop this entry
    # for a single-hop tunnel.
    - host: localhost
      port: 2222
      user: someone
      auth:
        kind: password
        password:
          type: keyring
          service: nyd-ssh-jump
          account: someone
  target:
    host: db.internal.invalid
    port: 5432

postgres:
  user: dbuser
  password:
    type: keyring
    service: nyd-postgres-prod
    account: dbuser
  admin_database: postgres # optional; default `postgres`
  sslmode: prefer # optional; one of disable | prefer | require
```

- [ ] **Direct mode**: `mode: direct`, with `target` pointing straight
      at a locally reachable Postgres → the Postgres tab appears, the
      databases subtab loads; the Name / Owner / Encoding columns are
      filled; the templates (`template0`, `template1`) are not included;
      sorted alphabetically.
- [ ] **SSH tunnel mode with `kind: agent`**: `ssh-add -l` shows at
      least one identity → the tab loads without a password prompt,
      `ss -lntp | grep 127.0.0.1:` shows an ephemeral listener, and the
      databases subtab loads through. Closing the tab makes the listener
      disappear.
- [ ] **SSH tunnel with `kind: public_key`** and an encrypted key: the
      `passphrase` provider fires exactly once (e.g. one `pass` call),
      and subsequent listings use the cached session (no second call).
- [ ] **SSH tunnel with `kind: password`** (bastion) and
      `password.type: keyring`: the login pulls the SSH password from
      the keyring; a wrong password → the tab shows the error banner
      "ssh auth failed: server rejected credentials" instead of an empty
      list.
- [ ] **Two-hop chain (jump server, DBeaver equivalent)**: `ssh:`
      contains two entries — e.g. a public key on hop #1 and a password
      on hop #2. Opening the tab authenticates both hops; on the bastion,
      `ss -tnp | grep <hop2-port>` shows an outgoing connect from the
      forked sshd process. A wrong password on hop #2 → banner "ssh auth
      failed (hop #1): …" (index 1 = the second entry). Hop #1 OK plus a
      wrong hop #2 host → banner "ssh channel error: open hop #1 (…): …".
- [ ] Faulty Postgres auth (e.g. a wrong `postgres.password`): the tab
      shows the error banner "postgres connect: password authentication
      failed for user …"; after correcting it and reloading, the list
      loads.
- [ ] Tunnel drop under load: cut the SSH session from the server (e.g.
      `pkill -f "sshd: alice"`) → the next reload reconnects silently
      (lazy reconnect in `PostgresClient`).
- [ ] **`query_timeout_secs: N` (adapter top level, optional)**: with
      e.g. `query_timeout_secs: 7` in `views/postgres-adapter.yaml`.
      Simulate a half-closed tunnel (e.g. a local iptables DROP rule on
      the forward port, or pause the bastion sshd process with
      `kill -STOP`). On the next reload the banner shows a countdown
      `… (0s/7s) → (1s/7s) → …`. After 7 s: the error banner
      "… : timed out after 7s; connection reset", followed by `Ready`.
      Another `r` → a fresh tunnel and session are built up lazily.
- [ ] **View retries (`retries: N` on a view in `views/postgres.yaml`
      or similar)**: with `retries: 2` and `query_timeout_secs: 7`.
      Block the tunnel as above. Expected: the banner shows the
      `Connecting/Busy` countdown of the 1st attempt; after 7 s the text
      flips to "Retrying (2/3) — list databases (0s/7s): … timed out
      after 7s; connection reset"; after another 7 s, "Retrying (3/3) —
      …"; after ~21 s in total the error becomes sticky as a
      "Fetch failed: …" banner and the retry status disappears. Release
      the tunnel, then `r` → the successful reload clears `fetch_error`.
- [ ] **`retries: 0` (the default)**: the same setup without
      `retries:` — the banner shows only one attempt and goes straight
      to "Fetch failed: …" without any `Retrying`.
- [ ] **Manual connect (`adapter.auto_connect: never`, the default)**:
      in `views/postgres.yaml`, either omit `auto_connect` in the
      `adapter:` block **or** set it to `never`. Start the TUI. Expected:
      the Postgres tab immediately shows the banner "Auto-connect
      disabled — press `r` to connect"; **no** connection attempts, no
      timeouts in the logs and no waiting. Switching subtabs with
      `d`/`t`/`s` also triggers **no** load — every subtab shows the same
      banner. The first `r` starts the first load (the banner becomes
      the `Connecting/Busy` countdown). After a successful load the
      banner disappears and normal behaviour is restored. Switching to
      an already-loaded subtab shows the cache; switching to one that
      has not been loaded shows "Auto-connect disabled …" again.
- [ ] **Manual connect without a reload action**: on a view with
      `auto_connect: never` but **without** a `type: reload` in
      `actions:`. The banner reads "Auto-connect disabled — no `reload`
      action configured for this view"; the tab stays empty permanently
      (a soft error, no crash).
- [ ] **Manual connect off**: `auto_connect: startup` → the tab loads
      automatically at start; no regression.
- [ ] **Without `query_timeout_secs`**: the previous behaviour — the
      banner shows only the elapsed time (`… (3s)`), no auto reset.
      (Optional, for regression only.)
- [ ] The databases subtab has **no** actions (only the default reload
      via `r` if that is bound globally); `e` / `c` / `a` show "Action …
      not exposed by node".
- [ ] `transport.mode: ssh_tunnel` without an `ssh:` block → the tab
      appears with a red banner "Invalid Postgres config:
      transport.mode=ssh_tunnel requires an `ssh:` block"; the list is
      empty.
- [ ] An unknown field under `postgres:` (e.g. `schema:`) → the tab
      stays empty with the banner "Invalid Postgres config: unknown
      field `schema` …" instead of silently accepting it.

### Postgres — table rows drill-down (`o` → split right)

Precondition: `views/postgres.yaml` contains the `Rows` child with
`key: o`, `split: right ratio 0.8`, `pagination: server page_size 100`.
The drill-down uses `query_rows` with `ORDER BY ctid` and
`LIMIT/OFFSET`.

- [ ] Press `o` on a table row → a new pane opens on the right
      (ratio 1:4: narrow on the left, wide on the right), accent border
      on the right pane, dimmed border on the left. The right pane loads
      up to 100 rows.
- [ ] Columns are derived from the data automatically (no `columns:`
      entry in the YAML), all of them equally wide, the header shows the
      Postgres column names.
- [ ] NULL values appear as `(null)`; non-text columns (for example
      `int`, `timestamptz`, `bool`, `jsonb`) are rendered as text
      correctly.
- [ ] `>` loads the next block of 100 (the footer shows `100–199`), `<`
      goes back to the previous one. This also works on a table with more
      than 200 rows.
- [ ] On a small table (< 100 rows): `>` is a no-op (no has_next).
- [ ] A table with an unusual column name (for example one containing
      `"`) → the query must not crash, the column is quoted correctly.
- [ ] `backspace` closes the right pane / drills back (depending on the
      pane position); the list of tables in the left pane is preserved.

## Split-Pane (Phase 2 + 3 + 4)

Phase 2 added manual splits, the defaults are now `wv`/`ws`/`wq`
(leader `w`, formerly `ctrl+w`). Phase 3 opens splits during a drill-down
via `split:` in the ChildDef. Phase 4 adds a letter tag per pane and a
`<leader><letter>` switcher. The `pane_tags` alphabet is filtered against
the action keys (v/s/q in the defaults) automatically so that nothing
collides.

### Phase 2 — manual splits

- [ ] Open any content tab (Jira/Taiga/Postgres) → `wv` → a second pane
      on the right, accent border on the right pane, dimmed border on the
      left one; a fetch fires for the new pane.
- [ ] `wq` on the right pane → it closes, the left pane gets the focus
      back, the border disappears (single leaf).
- [ ] `ws` → split at the bottom; navigate independently in each pane.
- [ ] Drill into a Postgres database in the left pane; split with `wv`;
      drill on differently in the right pane → both keep their own
      drill-down state.
- [ ] Switch subtabs (for example Taiga tickets ↔ notifications) while a
      split is open in the current subtab → the other subtab tree
      (single leaf) appears, the original split state is intact when
      switching back.
- [ ] The sort overlay (`S` in Jira/Taiga) only appears on the focused
      pane.
- [ ] Action bar / breadcrumb adapt to the focused pane after a split.
- [ ] Input mode guard: while a fuzzy filter (`f`), a search (`/`) or the
      cmdline (`:`) is active → `w` is written into the input field as an
      ordinary character, NOT interpreted as the leader (otherwise `w`
      could not be typed in the search text).

### Phase 3 — `split:` on a ChildDef

- [ ] Configure a `children:` entry with
      `split: { direction: right, ratio: 0.5 }` in a YAML view → the
      drill key (Enter / Open) opens the child level as a new pane to the
      right of the current one, focus on the new pane.
- [ ] `direction: bottom` → new pane at the bottom.
- [ ] `direction: left` / `direction: top` → new pane to the left of /
      above the source.
- [ ] `ratio: 0.7` → the new (drilled) pane gets 70 % of the space.
- [ ] Without `split:` → classic in-place drill-down (no new pane).
- [ ] Press the back key (`Esc`/`h`) in the new split pane → it returns
      to the parent list (the NavFrame holding the parent items was
      carried over to the new pane during the split drill).
- [ ] `wq` on the split-drill pane → closes back to the single-pane view;
      the source pane is unchanged.
- [ ] Adapter cache: split-drill twice in a row (close first, then again)
      → the second request is served from the cache immediately, no
      duplicate HTTP calls (the `Arc<dyn ContentAdapter>` is shared).

### Phase 4 — letter tags + `w<letter>`

Default alphabet `asdfghjkl`, auto-filtered against v/s/q (= the action
keys of the default window bindings) → effective alphabet `adfghjkl`.

- [ ] Single pane: no border, no visible tag.
- [ ] `wv` → split to the right. The left pane shows `a` at the top left
      of its border, the right one `d` (each styled: the focused pane in
      the accent colour and bold, the unfocused one dimmed). `s` is
      skipped because it is reserved as an action key.
- [ ] `wd` → the focus jumps to pane `d`; the border titles swap colours
      (`d` → bold/accent, `a` → dim). The action bar now shows the
      actions of pane `d`.
- [ ] Press `wv` once more in the focused pane → a third pane with tag
      `f` (the next free letter after `a` and `d`).
- [ ] `wa` → focus back on the first pane. Tag assignments stay stable
      (no re-layout of the letters).
- [ ] Close pane `d` (`wq`) → tag `d` is free again. Split the remaining
      pane `f` once more → the new pane gets `d` (recycled) instead of
      `g`.
- [ ] `w` followed by an unassigned letter (for example `z`, or a letter
      that is in the alphabet but carries no pane) → no action, the chord
      is aborted cleanly (`window_pending` back to `None`).
- [ ] Set `pane_tags: "qwert"` in `tui.yaml` → after a restart panes get
      their tags from `wert` (`q` is the close action and is filtered
      out).
- [ ] Change the `window:` bindings in `tui.yaml` to `gv`/`gs`/`gq` →
      after a restart the switcher works with leader `g` (`gv` = split
      right, `ga` = switch to pane `a`). The default alphabet is filtered
      against v/s/q (same filter output).
- [ ] Switching subtabs with active splits: the tag allocation of one
      tree does not affect the other (each tree has its own allocation,
      starting at `a`).

### Pane tags in the shortcut surfaces

- [ ] Split a Jira/Postgres/SQLite pane with `wv`, then `o s` (shortcut
      overview) → a `Window ...` section listing `w v`/`w s`/`w q`/`w
h`/`w l` **and** one row per pane (`w a`, `w d`, …) named after the
      pane it focuses; the pane you are in reads `(current)`.
- [ ] Drill the right pane into a child level → its row's name gains the
      level (`… › <level>`), and it stays put while the cursor moves
      within that pane.
- [ ] `o k` (shortcut menu) → the same rows in the context scope; try to
      rebind a `w <tag>` row → refused as read-only, while `w v` is
      rebindable as before.
- [ ] Hold `w` → the which-key popup is headed `Window ...` and lists the
      tags with their pane names.
- [ ] On a view **without** `window_ops: true` (for example Tasks) none
      of these rows appear in the overview, the menu's context scope or
      the popup.
- [ ] Unsplit pane → the static chords are listed, but no tag row.

### Phase 4 follow-up — chord precedence + action-bar mode

- [ ] **Chord precedence over other handlers**: a pane `s` (with tag `s`)
      cannot actually come into existence, because `s` is reserved as an
      action key — so try a subtab switch as a stand-in: in a view with
      subtab key `i` (Taiga **items**) press `w`, then `i` → the subtab
      does **not** change, the chord resolves cleanly as **unbound** (the
      action bar is normal again). Previously the subtab switch would
      have snatched the `i` away.
- [ ] With saved-query shortcuts configured (for example `1` loads "My
      Bugs"), press `w1` → no saved query is loaded, the chord is
      discarded.
- [ ] **Action-bar mode indicator**: press `w` → on the left the action
      bar shows, in bold and in the accent colour, the label `WINDOW`
      followed by the hints `v split right`, `s split down` and
      `q close pane` (with several panes open also `<a/d/…> switch
pane`).
- [ ] Resolve any chord (for example `wv`) → the action bar falls back to
      the normal hint list (without the `WINDOW` label).
- [ ] Press `w` while an input is active (`f` fuzzy / `/` search / `:`
      cmdline) → no `WINDOW` display, `w` is written into the input
      field.

## Coupled-Split (Phase 1)

Precondition: `~/.config/not_yet_done/views/postgres.yaml` sets
`split.coupled: true` on the `Rows` child. Parent pane = table list,
child pane = rows view.

- [ ] Focus the table list, press `o` on table T1 → the right split
      opens, loads the rows of T1, the focus is on the new rows pane.
- [ ] Switch back into the table pane (`wa` or similar), select another
      table T2, press `o` → the existing rows pane reloads onto T2 (no
      new split appears). The focus stays on the table pane.
- [ ] Several switches in a row (T1 → T2 → T3) → always the same rows
      pane, the columns adapt to the respective table (auto-derived
      columns).
- [ ] Press `wq` in the rows pane (close it manually) → the backlink in
      the table pane is released; the next `o` opens a new split again.
- [ ] Close the table pane (the parent) with `wq` → the rows pane (the
      child) is closed along with it (cascade), the focus moves to a
      remaining pane (for example the schema pane in a deeper drill
      hierarchy).
- [ ] Cascade collision guard: if only the two coupled panes are open
      (tables + rows, nothing else), `wq` on the table pane → the close
      is discarded (the tree would otherwise be empty); the user has to
      close the child manually first.
- [ ] A different ChildDef without `coupled: true` (or without `split:`)
      → behaviour unchanged; classic split drill or in-place drill-down.

## Action-Chains (Phase 2)

Precondition: a chain is defined at ChildDef level in a content-tab YAML
(for example `postgres.yaml`), such as:

```yaml
- name: Rows
  key: o
  node_type: "postgres:row"
  split: { direction: right, ratio: 0.8, coupled: true }
  action_chains:
    "ctrl+n":
      [window.focus_parent, common.list_next, content.open, window.focus_child]
    "ctrl+p":
      [window.focus_parent, common.list_prev, content.open, window.focus_child]
```

- [ ] `ctrl+n` in the coupled rows pane → the focus jumps to the parent
      pane (table/schema), the next row is selected, `content.open`
      hot-replaces the rows pane, and afterwards `window.focus_child`
      moves the focus back into the rows pane holding the data of the
      next row. The sequence feels atomic (no flicker).
- [ ] `ctrl+p` likewise, backwards.
- [ ] Add a global chain to `tui.yaml` under
      `key_bindings.action_chains:`, for example
      `"ctrl+]": [common.list_next]`. In every tab `ctrl+]` moves one
      step down — in tasks/trackings too, because the chain ends up in
      the global scope.
- [ ] A ChildDef chain overrides a global chain: define the same key in
      the ChildDef and globally → the ChildDef chain runs, the global one
      stays silent.
- [ ] Disable a chain on one level: `"ctrl+n": ~` in a ViewDef → in that
      subtab `ctrl+n` does nothing (even if a chain is defined globally;
      no fall-through).
- [ ] Abort on error: the chain consists of `window.focus_parent`
      followed by `content.open`, and no parent pane can be linked from
      the focus → a notification reading `chain ctrl+x: step N aborted:
…`, the following steps are not executed.
- [ ] Validation at config load: `[global.quit]` as a chain entry → the
      app start aborts with a `not chainable in V1` error.
- [ ] Validation at config load: `[content.warp]` as a chain entry → the
      app start aborts with an `unknown content action` error.
- [ ] Validation at config load: `[list_next]` (without the `common.`
      prefix) → the app start aborts with a `missing <section>.` error.
- [ ] Chain bindings do NOT take effect while a popup or a mode input is
      active (cmdline `:`, search `/`, fuzzy `f`, saved-query menu,
      adapter credentials popup). Type a chain key in between → the popup
      swallows it as usual.

## Column-Cursor

Per-view / per-ChildDef opt-in (`column_cursor: true`). It adds a column
selection on top of the row selection: the row via the `RowSelected`
style, the column via `ColumnSelected`, the intersecting cell via
`CellSelected`. Navigation: `ColumnLeft`/`ColumnRight` (default
`left`/`h`, `right`/`l`). Currently enabled for the Postgres `Rows`
level (and only there).

Precondition: `not-yet-done-tui` installed from the current `master`, and
`~/.config/not_yet_done/views/postgres.yaml` carries
`column_cursor: true` on the `Rows` child.

- [ ] Postgres tab → database → schema → table → `o` (rows). In the rows
      pane: row highlight as usual; on top of that the first column is
      highlighted; the cell at (row 0, column 0) is styled differently
      again where they intersect.
- [ ] `l` and `right` move the column cursor to the right; clamped at the
      last cell of the row (no wrap).
- [ ] `h` and `left` move to the left; clamped at 0.
- [ ] Coupled chain switch (`ctrl+n` / `ctrl+p`): after `content.open`
      followed by `window.focus_child` the column cursor is back at 0 (a
      fresh drill into a `column_cursor` child starts at 0).
- [ ] Drill back out (for example `backspace` from rows into tables): the
      column highlight disappears (tables has `column_cursor: false`).
- [ ] Drill back into rows: the column cursor sits at 0 (fresh drill;
      NavFrame restoration only applies if both levels have the cursor
      enabled).
- [ ] Page switch via `>` / `<` in the rows pane: the column position is
      preserved (for example cursor on column 3, page 2 still shows the
      cursor on column 3, provided the row has at least that many columns
      — clamped otherwise).
- [ ] Other views (tasks, trackings, Jira, Taiga): no column highlight.
      `h`/`l` do nothing (or behave according to whatever other user
      mappings exist, but in any case no column movement).
- [ ] User override in `tui.yaml` under `key_bindings.common`:
      `column_left: ["a"]` → `a` moves the column cursor; `left` / `h`
      are overridden.

## Configurable row nav (bug fix)

ContentView no longer routes `j`/`k`/`g`/`G` in a hardcoded way; all four
keys go through `CommonAction::ListNext/Prev/First/Last`.

- [ ] Set `key_bindings.common.list_next: ["x"]` in `tui.yaml` → in the
      Postgres tab and in tasks `x` now moves down; `j` and `down` no
      longer react (unless an additional default entry brings them back).
- [ ] Default without a user override: `j`/`k`/`down`/`up` work in all
      tabs (tasks, trackings, Postgres, Jira, Taiga).
- [ ] `h` no longer triggers a `back` action and `l` no longer triggers an
      `open` drill (unless the user brings them back via
      `key_bindings.content.back` or `.open`).

## Horizontal scroll (coupled to the column cursor)

When the column cursor moves to a column whose right edge lies outside
the pane width, the table scrolls horizontally along (snapping to the
column boundary). The indicators `‹` / `›` in the header row report
hidden columns on the left/right. Only active with `column_cursor: true`
(variant A, coupled to the existing flag).

Precondition: a Postgres tab with a table whose row width exceeds the
pane width — tables with many or with wide columns are suitable. The rows
pane of the default `postgres.yaml` split is 80 % wide; very wide tables
are enough, otherwise make the terminal narrower.

- [ ] Postgres → database → schema → table → `o` (rows): the cursor sits
      on the left at column 0; no `‹` indicator; `›` appears when columns
      on the right are hidden.
- [ ] Press `l` repeatedly: as soon as the cursor column runs out of the
      visible area on the right, the view scrolls along by one column
      (header and rows in sync). The cursor highlight stays fully
      visible.
- [ ] The left indicator `‹` shows up as soon as `scroll_col_offset > 0`
      and disappears again when scrolling back to 0.
- [ ] `h` back: the view scrolls back (snapping to the column boundary,
      no half columns). With the cursor at 0 the `‹` is gone.
- [ ] Coupled chain (`ctrl+n` / `ctrl+p`): after drilling onto a new row
      and `window.focus_child` the cursor starts at column 0 → the scroll
      is reset to 0.
- [ ] Drill back out (tables, without `column_cursor`): no indicator, no
      traces of scrolling — the table is rendered truncated as before.
- [ ] Drill back in (rows): cursor and scroll start fresh at 0.
- [ ] Page switch `>` / `<` with the cursor far to the right: the cursor
      position stays; the scroll offset is reset in `set_rows` and
      `view()` re-snaps immediately, so that the cursor column is visible
      again.
- [ ] Make the terminal very narrow (1–2 columns fit): cursor and scroll
      stay coherent, no crash, no empty render.
- [ ] Make the terminal very wide (all columns fit): no indicator, the
      scroll offset stays 0 or snaps back to 0.
- [ ] Views without `column_cursor` (tasks, trackings, Jira, Taiga, the
      list of databases): no `‹`/`›` indicators, no horizontal scroll,
      render behaviour identical to before the feature.

## Auto column sizing (Postgres rows)

For tables with a dynamic schema (the `current_columns` auto fallback —
above all Postgres rows) the adapter builds
`ColumnDef { sizing: "auto" }`. In the sizer,
`width = clamp(max(header_w, content_max), min, max)` applies with the
defaults `min=5`, `max=11`. Auto columns do not respect the pane budget —
horizontal scrolling catches the overflow.

- [ ] Postgres → drill through database → schema → table and land in a
      table with many columns. Symptom **before**: `2…  …  …  …  …`.
      **After**: every column shows either its header (if ≤ 11 chars) or
      its content up to 11 chars; no more `…` spam.
- [ ] A column with a header longer than 11 (for example
      `transaction_timestamp`): the header is cut to 11 chars
      (`transactio…` or similar, via fit_aligned), the content likewise.
- [ ] A column with a short header and very short content (`id` with the
      values `1`, `2`): the column is at least 5 characters wide (min
      floor).
- [ ] Horizontal scrolling takes effect when the columns do not fit into
      the pane in sum: the `‹`/`›` indicators appear, `l`/`h` (or the
      configured column-cursor keys) navigate across column boundaries.
- [ ] Per-column override in the YAML: set a column to
      `sizing: "auto(3, 30)"` in a `ChildDef.columns` list. The column
      respects the new bounds (min 3, max 30).
- [ ] Tables with explicitly configured columns (the database / schema /
      table lists with `sizing: "max"`): unchanged, no auto behaviour.
- [ ] Tables without `column_cursor` (tasks, Jira) stay unchanged — the
      auto fallback does not apply there (they all have `columns:`
      lists).

## Postgres query editor (`Q`)

Pressing `Q` on a Postgres table (drill-down
`Database → Schema → Tables → <table>`, at the rows level) opens an
external `$EDITOR` with a `.sql` file. Layout:

```
-- Scratch area: notes, helper SELECTs. Lines above the marker
-- below are ignored on every :w.

-- ▼ THIS SQL WILL BE EXECUTED ON SAVE ▼

SELECT * FROM "<schema>"."<table>";
```

On every `:w` the area **below** the marker is executed against the
adapter. Successful result sets replace the items in the active pane
(dynamic columns pick up the auto sizing). Errors land in the familiar
query error bar — the file is **not** modified. On `:wq` with a last run
that errored, the file is reopened with a comment banner block
(`-- ─── ERRORS ───`). Successfully executed buffers are persisted under
`<XDG_DATA_HOME>/not_yet_done/postgres/<instance_id>/queries/<schema>/<table>.sql`
(crash-resistant, survives a restart).

- [ ] Postgres tab → database → schema → tables → a table. The action bar
      shows `Q edit query` (or a comparable hint).
- [ ] `Q` opens `$EDITOR`. The default buffer contains the marker line
      plus `SELECT * FROM "<schema>"."<table>";`. The quotes used are
      `"…"`, schema and table identical to the drill-down source.
- [ ] `:w` without changes → the items are reloaded with the default
      `SELECT *`. The status bar shows `N row(s)` or similar.
- [ ] Change the query to `WHERE id = …` and `:w` → the pane filters down
      to the matching rows, the columns adapt.
- [ ] Introduce a syntax error (`SELEC * …`) and `:w` → the query error
      bar shows the Postgres error. The items in the pane stay unchanged.
      The file (in the editor) shows **no** banner yet.
- [ ] `:wq` with the broken query → the editor reopens with a leading
      `-- ─── ERRORS ───` block. The banner disappears on the next `:w`
      with a corrected query (no stacking).
- [ ] Multi-statement query, for example `BEGIN; UPDATE … ; ROLLBACK;`.
      On `:w` the status bar shows the result of the **last** statement
      (`ROLLBACK` → `0 row(s) affected`). With a final `SELECT * FROM …`
      its rows are rendered.
- [ ] `UPDATE …` without `RETURNING` as the only statement → the pane
      stays unchanged (no items), the status bar shows
      `<n> row(s) affected`. After another `:w` with a `SELECT` the
      updated items become visible.
- [ ] Remove the marker line from the buffer and `:w` → the **entire**
      buffer (including the "scratch" comment) is executed. Postgres
      ignores SQL comments, so effectively the `SELECT` runs. Write the
      marker back → the scratch protection is in effect again.
- [ ] Close the editor (`:wq` with a successful last run) → done, no
      reopen loop. The TUI returns to the result list.
- [ ] `Q` again on the same table: the persisted buffer (including the
      last `WHERE` clause) appears, **not** the default. The file path
      `<XDG_DATA_HOME>/not_yet_done/postgres/<instance_id>/queries/<schema>/<table>.sql`
      exists.
- [ ] `Q` on a **different** table: its own buffer, its own file. Table
      editors do not affect each other.
- [ ] At root level (the list of databases, no drill-down): `Q` does
      **not** trigger the SQL editor (the existing JQL/JSON editor path
      stays unchanged).
- [ ] Other adapters (Jira / Taiga): `Q` opens **no** SQL editor (either
      a notification "Adapter does not support custom queries" or the
      previous logic, depending on the level).

### Multi-instance (two Postgres tabs)

Precondition: two view configs in `~/.config/not_yet_done/views/` with
the same `adapter.type: postgres` but different `adapter.id:` (for
example `id: prod` and `id: staging`), which may both point at the same
database.

- [ ] App start: both tabs load, no duplicate-ID error.
- [ ] In tab `prod`, table `public.users` → `Q` → type a query of your
      own and `:w`.
- [ ] In tab `staging`, the same table `public.users` → `Q` → type a
      different query and `:w`. Both pane contents show their respective
      filter.
- [ ] On disk: two separate paths exist —
      `…/postgres/prod/queries/public/users.sql` and
      `…/postgres/staging/queries/public/users.sql`.
- [ ] Restart the app, press `Q` in both tabs → each loads the buffer
      last saved for that tab, no cross-talk.

## Tree mode (phases 0–7)

Precondition: `~/.config/not_yet_done/views/postgres.yaml` carries
`tree_label: name` on the `databases` view **and** on the ChildDefs
`Schema` and `Table`. `Rows` stays without a `tree_label` (leaf →
split). A reachable Postgres instance is configured.

### Render + expand/collapse (phases 1–3)

- [ ] App start, Postgres tab → `databases` subtab. Cursor on row 0,
      the glyph `▶` in front of the database name, all other columns
      (`Owner`, `Encoding`) filled — cursor level = root.
- [ ] `Enter` (or `l`) on a database → the glyph switches to `▼`, below
      it indented schema rows with their own `▶`. The header columns do
      **not** switch (the cursor is still on root).
- [ ] Move the cursor onto a schema row with `j` → the header switches to
      the schema columns (`Name`, `Owner`), the schema row now shows
      content in both columns. The database row above it only has content
      in the `Name` column (with `▼`), the other columns are empty.
- [ ] `Enter` on a schema row → the tables appear indented, the cursor
      stays on the schema and can move down onto a table with `j`.
- [ ] Cursor on a table → the header switches to the table columns
      (`Name`/`Owner`/`Rows (est.)`).
- [ ] `Enter` (or `l`) on a table row → a split pane on the right with
      the `Rows` content (the tree pane on the left is preserved). The
      tree pane keeps its cursor and its expanded set.
- [ ] Open a second subtree: expand another database while the first one
      is still open — both subtrees are visible at the same time.
- [ ] `Enter` on an expanded row (with `▼`) → it collapses, the children
      disappear, the glyph goes back to `▶`.

### Back key (phase 4)

- [ ] Cursor on a schema row below an expanded database → `gh` (or the
      configured back key) → the cursor jumps back to the database row
      **and** the database collapses (`▼` → `▶`, children gone).
- [ ] Cursor on a database row (depth 0) → `gh` → no-op (no window close,
      no pane close).

### Smart collapse on `backspace` (used to be `c`)

> Since the action-bar refactor the smart collapse sits on `backspace`
> (no longer on `c`), so that `c` opens the ColumnConfig popup
> **everywhere**. `backspace` is already the "one level back" gesture
> (`Back`) anyway: in tree mode `Back` collapses to the parent node,
> which deliberately overlaps with the smart collapse.

- [ ] Cursor on an expanded database row (with `▼`) → `backspace` → the
      database collapses (`▼` → `▶`, children gone), **the cursor stays
      on the same row**.
- [ ] Cursor on a schema row (depth 1) that is **not** expanded itself →
      `backspace` → the parent database collapses and the cursor jumps up
      to the database row.
- [ ] Cursor on an expanded schema row (depth 1, with `▼`) → `backspace`
      → the schema collapses, the cursor stays on the schema row.
- [ ] Cursor on a collapsed top-level database (depth 0, `▶`) →
      `backspace` → no-op (no window close, no beep).

### Action-bar active state + `c` = columns (refactor 2026-06-15)

- [ ] `c` opens the ColumnConfig popup **on every content tab** — in tree
      mode too (tasks/trackings/Postgres tree). The shortcut appears as
      `c columns` in the upper action bar.
- [ ] While a popup or mode is open, the matching top-bar hint lights up
      (accent, bold and underlined): `d delete` during the y/n
      confirmation, `q queries` during the query menu, `u group` during
      the group menu, `c columns` during the ColumnConfig popup,
      `e edit`/`a add` while the editor session is open, `J jump` in jump
      mode, `s track` while a tracking is running, `C cut` with an armed
      cut, and the script hint while a detached script is running.
- [ ] There is **nothing** left in the upper action bar that cannot be
      activated: Confluence's `o open in browser` and `d download` have
      moved down into the status bar.

### Pagination inside the tree (phase 5)

Precondition: a database with more schemas than the configured
`page_size` (or a schema with more tables than `page_size`).

- [ ] Expand a database with many schemas → below the loaded schemas the
      placeholder `… load more` appears as the last row (glyph `…`).
- [ ] Cursor on the placeholder → `Enter` loads the next page and appends
      it **above** the placeholder. If further pages are available, the
      placeholder stays visible as the last row; otherwise it disappears.
- [ ] Do not double-click while a pagination load is running — the
      placeholder must not be triggered twice (the cursor moves to the
      first newly loaded row beforehand).

### Filter / search in the tree (phase 6)

Precondition: the `databases` view has `actions.fuzzy_filter` (key `f`)
and `actions.search` (key `/`) — both defined on exactly ONE tree level
(a validator constraint).

- [ ] `f` at root level → type `pub` (or another snippet matching at
      least one database) → only matching databases are visible; already
      expanded subtrees of matching databases stay open. Databases that
      do not match disappear along with their children.
- [ ] With the filter active, now expand another database (its children
      are not in the cache yet) → the async load runs, new schemas
      appear. The filter is defined on the **root** level, so it does not
      apply to schemas (all schemas are shown).
- [ ] (Optional, if `fuzzy_filter` has been moved to the `Schema`
      ChildDef temporarily for the test) Filter active with a snippet
      matching only one schema → expand a new database → the newly loaded
      schemas are checked against the active filter, non-matching ones
      stay hidden. (Unit test:
      `tree_apply_children_respects_active_filter_at_load_time`.)
- [ ] Clear the filter (`Esc` / backspace until empty) → all rows are
      back.
- [ ] `/` search → type → the cursor jumps to the next matching row. The
      search skips pagination placeholders; n/N cycle through the
      matches.

### Keymap per cursor level (phase 7)

- [ ] At root level the action bar shows the actions of the `databases`
      view (at least `f` filter, `/` search).
- [ ] Move the cursor down onto a schema with `j` → the action bar
      switches to the schema-level actions (provided any are defined on
      the Schema ChildDef). The global actions (`fuzzy_filter`, `search`,
      `text_search`) of the root view stay available.
- [ ] Move the cursor further down onto a table → the action bar switches
      again.

### Refresh + action chains

- [ ] `r` on the tree pane (cursor at root) → the root list is reloaded,
      the expanded set is preserved (where possible).
- [ ] In split mode (tree on the left, rows on the right): `ctrl+n` /
      `ctrl+p` — the chain `window.focus_parent`, `common.list_next`,
      `content.open`, `window.focus_child` — navigates from the rows pane
      to the next row of the table above. The tree pane stays unchanged.

## Multi-tree continuation + DB-level scripts (MT-1 … MT-4)

Precondition: `~/.config/not_yet_done/views/postgres.yaml` has **two**
tree-continuing children below the `databases` view:

- `Schema` (`node_type: "postgres:schema"`, `tree_label: name`)
- `DB Script` (`node_type: "postgres:db_script"`, `tree_label: script`)

Both on the same level, with different `node_type`s → the validator
accepts them (rule 3 of MT-1a).

### Validator check (MT-1a)

- [ ] App start with the config above → no validator error, the tab loads
      normally.
- [ ] Copy two tree children with an **identical** `node_type` into one
      view (for example `node_type: "postgres:schema"` twice) → the app
      refuses the reload with the error **"ambiguous tree continuation —
      duplicate node_type 'postgres:schema' used by both tree-continuing
      children …"**.

### Multi-branch expand (MT-1b/c/d + MT-2)

Preparation: create at least one DB script by hand, so that the DB
scripts branch has something visible when expanded:

```sh
mkdir -p ~/.local/share/not_yet_done/postgres/<instance_id>/db_scripts/<db>
printf '%s\n%s\n%s\n' '-- scratch' '-- ▼ THIS SQL WILL BE EXECUTED ON SAVE ▼' 'SELECT 1;' \
  > ~/.local/share/not_yet_done/postgres/<instance_id>/db_scripts/<db>/hello.sql
```

- [ ] App start, Postgres tab → `databases` subtab → expand a database
      (`Enter`/`l`). **Two** branches appear below the database, in the
      order given in the YAML: schemas first, then the DB script `hello`.
      Each with its own `▶` glyph.
- [ ] During the load (briefly) → the banner shows **"loading"** until
      both branches are loaded. They only appear together, not one at a
      time.
- [ ] The branches follow the order of the YAML children (schema before
      DB script), regardless of which adapter call finished first.
- [ ] Expand the schema row further → the classic schema → table path
      still works.
- [ ] The DB script row is a leaf → no further `▶`, `Enter` does nothing
      (no drill-down defined).
- [ ] Collapse the database (`c` or `gh`) → **both** branches disappear.
- [ ] Expand the database again → both branches come back, same content.

### Mixed scripts subtab (MT-3)

- [ ] `s` (scripts subtab) → the list contains both table-level scripts
      (for example `default` from `queries/<db>/<schema>/<table>/`) and
      DB-level scripts (for example `hello` from `db_scripts/<db>/`).
- [ ] A DB-level row has the `Schema`/`Table` columns **empty**,
      `Database` and `Script` are filled.
- [ ] A table-level row has all four columns filled.

### Storage layout (MT-2)

- [ ] On disk: DB scripts live under
      `<instance_data_dir>/db_scripts/<db>/<script>.sql`, separate from
      the existing `queries/<db>/<schema>/<table>/<script>.sql`.
- [ ] Non-`.sql` files in the DB scripts directory (`notes.txt` or
      similar) are ignored, no crash.
- [ ] A missing `db_scripts/` directory ⇒ an empty DB scripts branch (no
      error).

## Cursor pagination & per-node actions (CP-1 … CP-9)

Precondition: a configured Postgres tab with the DB scripts branch as in
[multi-tree continuation](#multi-tree-continuation--db-level-scripts-mt-1--mt-4).
The per-node actions are set in `postgres.yaml`:

```yaml
- name: Scripts
  node_type: "postgres:db_scripts"
  actions:
    - { key: a, id: add }
  children:
    - name: DB Script
      node_type: "postgres:db_script"
      actions:
        - { key: X, id: execute }
        - { key: e, id: edit }
        - { key: d, id: delete }
      children:
        - name: DB Script Result
          node_type: "postgres:db_script_result"
          split: { direction: right, ratio: 0.8, coupled: true }
          pagination: { mode: cursor, page_size: 100 }
          column_cursor: true
          keybindings: { back: null }
```

### Add + edit (CP-9)

- [ ] Put the cursor on the **Scripts** group node (or directly on an
      existing DB script entry) and press `a` → the cmdline opens
      pre-filled with `:db-script-new <database> ` (with a trailing
      space). The user only types the name and presses Enter → a
      notification "Created DB script '<name>'", the editor opens on the
      new file automatically.
- [ ] The file ends up at
      `<instance_data_dir>/db_scripts/<database>/<name>.sql` with the
      default template (the scratch note, the marker line reading
      "THIS SQL WILL BE EXECUTED ON SAVE" between the two `▼`, and
      `SELECT 1;` as the body).
- [ ] `:db-script-new` with an invalid name (containing `/`, `\`,
      whitespace, a leading `.`, or empty) → a modal error, no file is
      created.
- [ ] `:db-script-new <db> <existing-name>` → a modal error "already
      exists"; the file on disk is unchanged.

### Execute + cursor result pane (CP-8 + CP-4 … CP-6)

- [ ] Press `x` on a DB script → a result pane opens next to it on the
      right (80/20 split). The columns follow dynamically from the
      SELECT.
- [ ] Build a body with `INSERT … SELECT * FROM generate_series(1, 500)`
      or similar, then a SELECT, `x` → the first 100 rows appear. `>` →
      the next 100. `<` → the cursor is re-opened at the start (NO
      SCROLL).
- [ ] Multi-statement body: a `CREATE TEMP TABLE t(x int)`, then an
      `INSERT INTO t VALUES (1),(2),(3)`, then `SELECT * FROM t;` → it
      runs and paginates over the final SELECT.
- [ ] DDL-only body (`VACUUM`, `ANALYZE`) → currently a notification
      "unpaged ExecuteQuery not implemented yet" (CP-9 not shipped).
- [ ] Close the result pane (`wq`/`Esc` on the pane) →
      `pg_stat_activity` shows **no** leftover idle-in-tx entry with the
      cursor statement.
- [ ] Start another long-running query while a cursor pane is open → the
      timeout (`query_timeout_secs`) tears down the whole pool; on the
      next `>` the cursor pane shows a "cursor lost" banner (no crash).
- [ ] Press `Enter` on a DB script (instead of `x`) → identical
      behaviour to `x`: the result pane opens, pagination works. This
      works both in flat mode (the scripts subtab) and in tree mode
      (databases → database → DB scripts → script row). Regression bait:
      before the fix the synthetic child `postgres:db_script_result` was
      reached through the generic drill path and ended in a
      `Fetch failed` error saying the node type
      `postgres:db_script_result` was not available. The routing now goes
      through `enter_action: execute` on the `DB Script` ChildDef in
      `postgres.yaml`. On top of that, `current_children` in tree mode
      now uses the `node_type_chain` of the selected row (instead of
      walking the first chain), otherwise the split would branch off into
      the wrong branch (for example schemas → schema → table).

### Edit (CP-8)

- [ ] Press `e` on a DB script → the SQL editor opens with the stored
      body. `:w` persists it **without** re-executing; a result pane that
      may be open does not change. The user has to press `x` explicitly
      to see the new version.
- [ ] Press `e` in **tree mode** as well (via `databases` → database
      expanded → the `DB Scripts` branch expanded → cursor on an
      individual script row) → the same editor opens. During the brief
      adapter pre-query the status bar may show the
      `list databases (Ns/Ms)` busy banner (that is expected —
      `get_by_id` validates the database name); the editor opens
      **afterwards**, not instead. Regression bait: before the fix the
      `EditorRequest` returned by the async dispatch was swallowed in
      `poll_load`.

### Delete (CP-9)

- [ ] Press `d` on a DB script → a confirmation popup "Delete DB script
      '<name>' in database '<db>'? (y/n)". `y` → a notification "Deleted
      DB script '<name>'", the row disappears (the pane is reloaded), the
      file is removed from disk.
- [ ] Pressing `d` again on an already deleted or missing file is
      idempotent — no error, the notification appears anyway.
- [ ] `n`/`Esc` in the confirmation popup → the file stays, the row
      stays visible.

### DB script folders (DSF)

Preconditions: a Postgres tab, tree mode (`d` on the tab), a database
expanded → the `Scripts` branch visible. `postgres.yaml` contains the DSF
cutover (DB Script Dir plus `recursive: true`). User config:
`~/.config/not_yet_done/views/postgres.yaml`.

#### DSF-1/2 adapter

- [ ] `a` on `Scripts` → the cmdline is pre-filled with
      `db-script new ` — type a script name and press Enter → a
      notification "Created DB script '<name>'", a new row appears below
      Scripts.
- [ ] `A` on `Scripts` → the cmdline shows `db-script new-dir ` — type a
      folder name and press Enter → a notification "Created DB-script
      folder '<name>'", a new folder row with a `▶` glyph appears below
      Scripts.
- [ ] Expand the folder row with `Enter`/`l` → empty (no children). `a` →
      the cmdline shows `db-script new ` — create a script below the
      folder. Filesystem check:
      `<instance_data_dir>/db_scripts/<db>/<folder>/<script>.sql`.

#### DSF-3 recursive ChildDef

- [ ] Folder row → `A` → create a new subfolder. The subfolder is
      expandable itself (`▶`). `A` inside it → one more level. Depths
      ≥ 3 work without a YAML change — `recursive: true` on the
      `DB Script Dir` ChildDef makes it its own tree-continuing child.

#### DSF-4 mark/paste move

- [ ] `m` on a script → a status-bar pill "⚓ marked: move:
      <db>/db_scripts/.../script" plus a notification "Marked '...' for
      move".
- [ ] Cursor on a folder row → `p` → a notification "Moved '<src>' →
      '<dst>' in <db>"; the source row disappears from its old parent,
      the folder row now contains the moved script. The pill disappears.
- [ ] Esc after `m` → a notification "DB-script move cancelled", the pill
      is gone.
- [ ] Mark a folder with `m` and `p` onto another folder → the whole
      folder subtree is moved (recursively, with its content).
- [ ] Attempt a cross-database paste (mark a script in DB1, paste it into
      DB2) → the error notification "Cross-database move not supported
      (DB1 → DB2)". The mark is kept, so that the user can pick a
      suitable target.

#### DSF-4 delete dir

- [ ] `d` on an empty folder row → a confirmation popup "Delete empty
      DB-script folder '<rel_path>' in '<db>'? (y/n)". `y` → a
      notification "Deleted DB-script folder '<rel_path>'", the row
      disappears.
- [ ] `d` on a **non-empty** folder row → confirm with `y` → the error
      notification "Delete folder failed: not empty (N entries)". The
      folder and its content stay unchanged.
- [ ] `n`/`Esc` in the confirmation → the folder stays.

#### DSF-5 cmdline namespace

- [ ] `:db-script` without a subcommand → the modal error "expects a
      subcommand (new | new-dir | rename | move | delete)".
- [ ] `:db-script unknown` → a modal error listing the valid
      subcommands.
- [ ] `:db-script new` without a name → the modal error "expects
      <name>".
- [ ] `:db-script rename foo/bar` → the modal error "invalid name
      'foo/bar' (no slashes or leading dot)".
- [ ] `:db-script move /` (absolute root) on a marked script → moves the
      script to the root of the `db_scripts/<db>/` directory.
- [ ] `:db-script move foo` (relative) with the cursor in the folder
      `bar` → the target directory becomes `bar/foo`.
- [ ] `:db-script delete` with the cursor on the `Scripts` group row →
      the modal error "selected row is the group node".

#### DSF-3 validator

- [ ] Set `recursive: true` without a `tree_label` in `postgres.yaml` and
      reload the tab → the validator error "recursive: true requires
      tree_label" (granular reload, the previous state stays active until
      it is fixed).

### DB-Script Table-Name Completions (TC-1 … TC-5)

Condition: a Postgres tab, at least one database with a few base tables
(`pg_class.relkind = 'r'`, schemas other than
`pg_catalog`/`information_schema`).

- [ ] Press `e` on a DB script → the editor opens. At the end of the
      buffer there is a single line of the form
      `-- table completions: tt_public__users, tt_public__orders, …`.
      Order: alphabetical by `(schema, table)`. No table from
      `pg_catalog`/`information_schema`/`pg_…` is listed.
- [ ] Copy a token or type it by hand: write
      `SELECT * FROM tt_public__users;` above the `QUERY_MARKER`, `:w`,
      then `x` on the row → the result pane shows the rows of
      `public.users`. The substitution replaced `tt_public__users` with
      `"public"."users"`.
- [ ] A table with a single underscore in its name (for example
      `user_orders`) verifies the boundary match:
      `tt_public__user_orders` becomes `"public"."user_orders"`.
      `tt_public__user` (if it exists) would **not** partially consume
      the `user_orders` token (the regex `\b` at `_` boundaries).
- [ ] An unknown token (`tt_xxx__yyy` with a non-existent table) stays
      unchanged. Postgres reports a syntax error at or near
      `"tt_xxx__yyy"` — the literal token is visible in the error banner,
      so that the user spots the typo immediately.
- [ ] `:w` without a change → the file on disk contains **no**
      `-- table completions:` line (verify with `cat` on
      `<instance_data_dir>/db_scripts/<db>/<script>.sql`). When opening
      it again with `e` the completion block is at the end again —
      regenerated from the current table list, not read from the file.
- [ ] Change or delete the completion line manually in the editor, then
      `:w` → that does not affect the persistence (the strip works on the
      prefix match `-- table completions: `). The next open shows the
      freshly computed line.
- [ ] An adapter without tables (an empty database) → the completion line
      is not appended at all (no orphaned header). The editor opens as
      usual.
- [ ] The substitution only fires if the query body contains `tt_` (fast
      path) — the steps above must not trigger a measurable extra round
      trip against the database when the user does not use tokens.
      Regression bait: before the feature there was no `tt_` path at all,
      the adapter executed the query verbatim.

### Node action resolver (CP-1)

- [ ] Press `Q` in a rows pane (`postgres:row`) → it opens the Q SQL
      editor of the parent table node (via
      `- { key: Q, id: edit_sql, target: parent }`).
- [ ] Keys that are bound by no action at all pass through as before
      (cursor movement, and so on).
- [ ] YAML with an empty action ID (`- { key: x, id: "" }`) or with two
      `actions:` entries on the same key → a validator error on reload,
      the tab goes into the broken state.

## Cross-app Linking (L1–L11)

Preconditions: at least one configured Jira view and one Taiga view, a
few tasks in the tasks database. Default key bindings for the actions
(all under the `gl` prefix): `glm` (mark), `glp` (paste), `glo` (open the
popup), `glb` / `glf` (jump back/forward), `:linkprune` (cmdline).

### Mark + paste (L5/L6)

- [ ] Cursor on a task in the tasks tab → `glm` → on the left the status
      bar shows the pill "⚓ marked: tasks/<uuid>"; a notification "Link
      mark armed: tasks/<uuid>".
- [ ] Switch tabs (to Jira, say) → the pill stays visible.
- [ ] On an issue in Jira → `glp` → a notification "Linked:
      jira/<inst>/<KEY> → tasks/<uuid>"; a database check with
      `select * from link;` shows the row.
- [ ] `glp` again on another Jira row → a second link row, the mark is
      kept.
- [ ] `Esc` (outside of popups and modals) → the pill disappears, a
      notification "Link mark cleared".
- [ ] `glp` without a mark → "No link mark armed (press M on a row
      first)"; no database write. (The notification wording is left over
      from L5, before the rebind; the behaviour is correct.)
- [ ] `glm` and `glp` on the same row → "Cannot link a node to itself";
      no database write.
- [ ] Postgres tab plus `glm` → "Nothing to mark for linking" (Postgres
      has no stable IDs).

### The `glo` popup (L7)

- [ ] `glo` on the Jira row pasted earlier → the popup "Links ·
      jira/…"; one line "← tasks/<uuid>" (incoming).
- [ ] `Enter` on it → the tab jumps to tasks, the pasted task is
      focused.
- [ ] `glo` there again → the popup shows "→ jira/<inst>/<KEY>"
      (outgoing).
- [ ] Typing filters the list; `↑`/`↓` move; `Esc` closes; `d` deletes
      the selected entry and refreshes the popup. If nothing is left →
      the popup closes and a notification "No more links for this node"
      appears.
- [ ] `glo` on a row without links → a notification "No links for this
      node".

### Stale link confirmation (L8)

Preparation: insert a broken link by hand, for example

```sh
sqlite3 ~/.local/share/not_yet_done/not_yet_done.db <<SQL
INSERT INTO link (id, source_ref, target_ref, created_at)
VALUES (lower(hex(randomblob(4)))||'-1111-1111-1111-111111111111',
        'tasks/<live-task-uuid>',
        'jira/<live-inst>/MISSING-9999',
        datetime('now'));
SQL
```

- [ ] `glo` on the live task → the popup shows
      "→ jira/<inst>/MISSING-9999".
- [ ] `Enter` → a confirmation modal reading "Stale link …", then on its
      own line either "no content tab …" or "Stale: ticket not found …"
      or similar, and finally "Delete from link table? (y/n)".
- [ ] `y` → a notification "Stale link deleted", the database row is
      gone, the `🔗` marker disappears on the next rebuild.
- [ ] With a second stale insert (for example
      `target_ref = 'nope/whatever'`): `glo` and `Enter` → the
      confirmation modal, `n` (or any other key) → a notification
      "Cancelled"; the row stays.
- [ ] With `target_ref = 'postgres/main/qrow:1'`: `glo` and `Enter` →
      **no** confirmation modal, but a notification "Link open failed:
      …NotSupported…" instead (Postgres is NotSupported in v1, not
      stale).

### Has-links column (L9)

- [ ] After a successful mark and paste above: in the tasks tab the `🔗`
      column carries a check mark for the linked task, other tasks do
      not.
- [ ] Trackings tab: running and historical trackings of **that** task
      show `🔗` as well (a fallback via `tasks/<uuid>`).
- [ ] Trackings tab in tree mode: the task node lights up, so does the
      entry node (the same fallback lookup).
- [ ] A Jira view without a `source: has_links` column → nothing
      changes.
- [ ] Add a column to an issue list in
      `~/.config/not_yet_done/views/jira.yaml`:

  ```yaml
  - key: links
    label: "🔗"
    source: has_links
    sizing: fixed(2)
  ```

  Restart the TUI → the linked Jira issue shows `🔗`, others do not.

- [ ] `glo` and `d` on the linked row → the `🔗` marker disappears on
      the next rebuild (a tab switch is enough).
- [ ] Postgres tab: the `🔗` column never lights up, no matter whether a
      stale row sits in the database (Postgres is excluded by design).

### Jump history `glb` / `glf` (L10)

- [ ] `glo` in the tasks tab → `Enter` on an outgoing Jira link → the
      tab switches to Jira, the issue is focused, there is no
      notification (no explicit "jumped" toast — intentional).
- [ ] `glb` → the tab switches back to tasks, the cursor sits on the
      original task, a notification "← tasks/<uuid>".
- [ ] `glf` → the tab switches to Jira again, the issue is focused, a
      notification "→ jira/<inst>/<KEY>".
- [ ] `glb` from the "initial state" (no link jumps made) → a
      notification "No back-history"; no tab switch.
- [ ] Several hops: `glo`/`Enter` from A→B, then from B→C → `glb` goes
      back to B, another `glb` back to A; `glf` twice brings C back.
- [ ] After `glb` to B: perform a **new** link jump B→D there → the
      forward branch (C) is discarded, `glf` from D no longer brings C
      ("No forward-history").
- [ ] Switching tabs via `1`/`2`/`3` pushes **nothing** into the history.
- [ ] A stale jump (a previously linked issue deleted on the server, or
      an adapter instance renamed): `glb` onto it → a notification
      "Back-jump failed: …", the entry is discarded from the stack (the
      next `glb` picks up the entry below it).

### `:linkprune` (L11)

Preparation: 2–3 live links plus at least one obviously stale one (as in
L8, say, or a tasks link onto a soft-deleted task).

- [ ] `:` → the cmdline opens, type `linkprune`, press `Enter`.
- [ ] A modal appears: "N of M link(s) are stale:", then one line per
      link of the form "tasks/… → jira/… (reason)", and finally "Delete
      all? (y/n)"; the list contains at most 5 sample refs, followed by
      "… and X more".
- [ ] `y` → the modal closes, a notification "Pruned N stale link(s)";
      the database check shows only the live links; the `🔗` column
      updates immediately (no tab switch needed).
- [ ] `:linkprune` again → the modal "Scanned M link(s). None are
      stale." (with M = the current live count).
- [ ] With an empty link table: `:linkprune` → the modal "No links in
      the database.".
- [ ] `:linkprune extra-arg` → the modal ":linkprune takes no
      arguments", no action.
- [ ] With a deliberately broken database connection (or the `link_repo`
      offline): `:linkprune` → the modal "link scan failed: …", no
      confirmation modal, no delete.
- [ ] Soft-deleted tasks and trackings count as stale: delete a task
      (lower-case `d`) → `:linkprune` lists the links pointing at it;
      after `y` they are gone.

### Deep link into a collapsed subtree (Confluence)

Background: a link points at a page that is not loaded at the moment. The
host then asks the adapter via `locate_node_path` where the node sits and
expands the path. Confluence returns
`[<space key>, <ancestor ids…>, <page id>]` for that — exactly the path
shape that `tree find` uses as well.

Precondition: a Confluence tab in tree mode, a page at least two levels
below the space home page.

- [ ] Navigate to a deep Confluence page, `glm` → the pill "⚓ marked:
      confluence/<inst>/<pageid>" (Confluence has stable IDs, so **no**
      "Nothing to mark" as with Postgres/SQLite).
- [ ] Onto a task in tasks → `glp` → the link is created.
- [ ] Confluence tab: **collapse everything** (`zm`) and switch tabs, so
      that the target row is definitely not loaded.
- [ ] `glo` on the task → `Enter` → the Confluence tab becomes active,
      the space and all ancestor pages expand, the cursor sits on the
      target page. No "is not among the loaded rows".
- [ ] Counter-check with a flat view: switch to a subtab without tree
      mode in the Confluence tab, then follow the same link → a
      notification "… is not on the current page (flat view — no path to
      expand)".
- [ ] Space whitelist: set `space_keys` in
      `views/confluence-adapter.yaml` so that the space of the target
      page is **missing** → restart the TUI, follow the link → no
      expansion, a notification "…can't locate it" (the tree has no node
      there). Reset the whitelist afterwards.
- [ ] Move the page to the trash in the Confluence web UI → follow the
      link → the stale confirmation modal (not NotSupported), `n` leaves
      the row in place.
- [ ] A comment as the target: `glm` on a comment of a deep page → link
      it → follow it → the path ends on the page, the comment itself is
      only focused if the subtab shows comments as children.

## In-app config editor (`:config`)

A cross-cutting feature: open the YAML configs under
`~/.config/not_yet_done/` in the external `$EDITOR` and reload them
in-process after saving — without restarting the TUI.

### 1. Fuzzy picker

- [ ] `:config` opens a SearchablePopup with all `*.yaml` files
      (recursively) under `~/.config/not_yet_done/`. The labels are
      relative to the config root (for example `tui.yaml`,
      `views/jira.yaml`, `views/jira-adapter.yaml`).
- [ ] Typing filters the list (fuzzy, the same matcher as the `gl`/`gs`
      popups).
- [ ] `Enter` opens the selected file in `$EDITOR`. `Esc` closes the
      picker.
- [ ] `:config jira` (with an argument) opens the picker list already
      filtered; if the argument matches exactly one file, the editor
      opens directly without the intermediate step.

### 2. Edit + save + reload — granular (view YAML)

- [ ] Edit a view YAML (for example change `tab.name` in
      `views/jira.yaml`), save and close `$EDITOR`.
- [ ] The notification "Reloaded view jira.yaml" appears.
- [ ] The tab name in the tab bar shows the new value.
- [ ] Other tabs (tasks, trackings, Taiga, Postgres) are unchanged — no
      data lost, no cursor jumps.

### 3. Edit + save + reload — full (tui.yaml / adapter YAML)

- [ ] Edit `tui.yaml` (change a theme colour, say) and save.
- [ ] The notification "tui.yaml reloaded"; the new theme takes effect
      immediately.
- [ ] Tasks and trackings tab: the data is reloaded (spawn_load ran), the
      selection is back at the default — accepted.
- [ ] Edit an adapter YAML (for example change the subdomain in
      `views/jira-adapter.yaml`) and save.
- [ ] The notification "All views reloaded after views/jira-adapter.yaml
      change"; the Jira tab uses the new adapter immediately (a new auth
      domain, say).

### 4. Failure case — parse error

- [ ] Insert an unclosed bracket into a YAML (`queries: [unclosed`) and
      save.
- [ ] The editor does **not** close — it is reopened immediately with the
      same buffer, an error banner above it (`# ─── ERRORS ───` …
      `# • YAML parse: …` … `# ─────────────────`).
- [ ] The file on disk was **not** overwritten (the old content stays).
      The old config keeps running normally.
- [ ] Leave the banner block in place and save a second time → only one
      banner block remains visible at the end (no stacking).
- [ ] Fix the error and save → the editor closes, the reload message
      appears as normal.

### 5. Failure case — validation error (semantic)

- [ ] Set `adapter.type: nonexistent` in `views/jira.yaml` and save.
- [ ] The file is written to disk (unlike with the parse error — the
      syntax was fine after all).
- [ ] The editor opens again with an error banner reading "Reload …
      failed: no adapter factory registered for type 'nonexistent'".
- [ ] In the background: the Jira tab **keeps running with the old
      config** (the old adapter is active). The user can tab over and see
      that nothing was lost.

## Cmdline shortcuts (`cmdline_shortcuts:`)

In `tui.yaml`, arbitrary `:command` strings can be bound to individual
keys or chords — without going through the `:` prompt.

```yaml
cmdline_shortcuts:
  F2: "config tui"
  "<c-comma>": "config"
```

- [ ] With the entry above: `F2` opens `tui.yaml` in the editor
      immediately, `Ctrl+,` opens the `:config` picker.
- [ ] A shortcut only fires if the key binds **no** typed action —
      standard keys (`q`, `j`, `k`, …) stay unchanged.
- [ ] A shortcut fires **before** the chord prefix fallback: a
      single-character shortcut on `m` would not break the `gl` chord
      detection (because `m` is not a prefix of `gl`), but it would also
      not be available if `m` were already an action.
- [ ] After `:config tui` → edit a shortcut → save: the new shortcuts
      take effect immediately (the tui.yaml reload includes them).
- [ ] **Built-in default** `T` → `tag`: with a tui.yaml without a
      `cmdline_shortcuts:` section (or with a section that does not
      define `T`, and where no `cmdline_shortcuts:` entry of the user's
      own existed before), `T` opens the tag menu. As soon as the user
      sets `cmdline_shortcuts:` explicitly, their block replaces the
      defaults — they have to add `T: tag` themselves if they want to
      keep it.

## Tasks tree expand/collapse

An expandable tree in the tasks tab. The sub-view keys are the views'
own: `t t` (tree) and `t l` (flat list). Folding is `enter` (toggle the
cursor node), `backspace` (collapse the cursor node's parent), `zr`
(expand everything) and `zm` (back to the configured depth). The initial
depth is `expand_depth` **on the view**, not a `tui.yaml` setting:

```yaml
# views/tasks.yaml — on the tree view
expand_depth: 2 # 0/unset = roots only, N = N levels, all = full cascade
```

Collapsed parents carry a `▶`, expanded ones a `▼`; both glyphs are
configurable per view via `tree_markers:` (`enabled`, `collapsed`,
`expanded`). There is no `(N)` child count any more, and no
`↵ expand/collapse` hint in the action bar — the fold hints live in the
status bar (`⌫ collapse`, `z Fold …`, `↵/l open`).

- [x] In the tasks tab: `t t` → the tree sub-view is active; `t l` → the
      flat list. Switching back and forth keeps the expand state.
- [x] With `expand_depth: 2` the tree initially shows levels 0 and 1;
      deeper nodes are hidden and their parents carry a `▶`. No `(N)`
      suffix anywhere.
- [x] `enter` on a collapsed parent → it expands, the glyph switches to
      `▼`, the children become visible.
- [x] `enter` on an expanded parent → it collapses, the glyph switches to
      `▶`, the children disappear.
- [x] `enter` on a leaf node → no-op (the cursor stays, no modal, no
      notification).
- [x] `backspace` (`content.tree_collapse`) on a child row → the parent
      branch closes and the cursor moves up onto the parent row.
- [x] `zr` → the cascade expands everything, loading missing children on
      the way; every parent shows `▼`.
- [x] `zm` → the tree goes back to `expand_depth`. It is purely
      subtractive: it drops every expansion deeper than the configured
      depth but does **not** re-open a node the user collapsed by hand.
      If nothing changes the cursor stays where it is; otherwise it lands
      on the first visible row.
- [x] `expand_depth: 0` (or the key left out) → after a reload only the
      roots are visible, and `zm` is the vim-style full collapse onto the
      roots.
- [x] Fuzzy filter `f f`: even with an empty input the whole tree is
      open; with text, the matches plus their ancestor chains stay
      visible and expanded.
- [x] First `Esc` clears the filter input — the tree returns to its
      previous expand state immediately; second `Esc` closes the input.
- [x] `:config tasks` → the picker opens `views/tasks.yaml` directly;
      changing `expand_depth` from 2 to 3 and saving re-renders the tree
      with four levels at once (the reload pipeline re-runs the cascade).
- [x] Restart the TUI: the expand state is **not** persisted; the tree is
      back at `expand_depth`.
- [x] The flat list (`t l`) shows neither glyphs nor indentation; rows
      are in depth-first order. Its status bar drops `⌫ collapse` and
      `↵/l open` but still offers `z Fold …`, although `zm`/`zr` are
      silent no-ops there.
- [x] Trackings tab (`t r`) → the tree draws `├──`/`└──` connectors but
      **no** `▶`/`▼` (its `tree_markers.enabled` is false) and no `(N)`;
      with `expand_depth: all` it is always fully open.
- [x] Notifications: the default for `dismiss_notifications` is `z c`
      (not `Z`). Trigger a notification, press `z c` → the notification
      bar is cleared. `:dismiss-notifications` without an argument does
      the same; `:dismiss-notifications foo` → the modal
      ":dismiss-notifications takes no arguments".
- [x] Dismissing is not deleting: `z c` clears the bars only
      (notification bar, alert bar, event notices, sticky notification,
      query error). The notification page (`z l`) still lists the same
      history before and after.

### `/` in the tree: superseded by the tree-find action

The built-in incremental `/` search with `n`/`N` and transient ancestor
expansion no longer exists — there is no `common.search` binding and no
transient expand state in the code. `/` is bound to the **tree find**
action (`type: tree_find`) instead, which searches the whole tree and
opens the path to a hit permanently.

- [x] Its behaviour is covered by the CT-1 … CT-14 sections further
      down ("tree find"); nothing of the old transient-expansion
      mechanism remains to test here.

## Tasks search: `find` with parameters

`find` on the tasks root takes optional parameters (README, "Searching tasks:
`find`"); `/` and every other `type: tree_find` binding invoke it, with the
binding's `args:` sent beside the typed text.

- [x] `nyd adapter tasks find --arg due_to=today --arg status=open` lists the
      open tasks due today, a task due tonight (23:59) included, with the
      columns status, due, not_before and parents.
- [x] `--arg overdue=true --arg sort=due` lists past-due open tasks, oldest
      first; `--arg created_from="2 weeks ago"` and
      `--arg tracked_from="last monday"` take natural dates.
- [x] `--arg text=<word> --arg in=both` also finds a task whose notes alone
      contain the word; without `in` the same word in the notes finds nothing.
- [x] Refusals are messages, not empty results: an unknown parameter, an
      unreadable date and `--arg under=<no such path>` ("under: no task named
      …") each fail with a message.
- [x] `--query-name <stored query>` narrows the search to that query's rows.
- [ ] TUI, tasks tab: `/`, type a word, Enter → behaves as before (tree
      expands to the first hit, `n`/`N` cycle).
- [ ] A binding with `args:` (the example's `D`, "Due today"): Enter on the
      empty input lands on the open tasks due today; typing a word first
      narrows them further. `/` with an empty input still does nothing.
- [ ] A binding whose `args:` name an unknown parameter shows the adapter's
      message in the status bar instead of hits.
- [ ] A saved query comparing a date (e.g. `[due, '<=', today]`) includes a
      task due later today: dates are compared in UTC, so a local-offset
      bound no longer sorts wrong against the stored UTC text.

## Tasks tree cut / paste (`:cut-node` / `:paste-node`)

Re-parent tasks in the tree without the edit form: first `mc` (or
`:cut-node`) on the source, then move the cursor onto the new parent,
then `mp` (or `:paste-node`). The database update happens **only** on
paste — nothing is touched before that.

- [ ] Tasks tab, pick any task, `mc` → a notification "Cut: … — paste
      with :paste-node (mp)". The tree is unchanged.
- [ ] Pick another task, `mp` → a notification "Moved: …". The tree is
      rebuilt, the source now hangs below the target.
- [ ] `mc` without a selection in tasks → the modal ":cut-node — no task
      selected".
- [ ] `mp` without a preceding `mc` → the modal ":paste-node — nothing
      cut (use :cut-node / mc first)".
- [ ] `mc` on a task A, then `mc` again on task B → the last cut wins
      (the notification describes B).
- [ ] `mc` on A, `Esc` → a notification "Cut cancelled". A subsequent
      `mp` → the modal "nothing cut".
- [ ] `mc` on A, cursor on A itself, `mp` → the modal "cannot paste a
      task onto itself". A stays cut (a second attempt is possible).
- [ ] `mc` on A, cursor on a descendant of A, `mp` → the modal "cannot
      move a task into its own subtree". The tree is unchanged.
- [ ] `mc` on A, cursor on the current parent of A, `mp` → a
      notification "already a child of the target", no database write,
      the cut is cleared.
- [ ] `mc` on A, `mp` on the root task B → A becomes a child of B, a
      notification "Moved: …".
- [ ] `mc` in the tasks tab, then switch to the trackings or a content
      tab and press `mp` → the modal ":paste-node only works on the Tasks
      tab".
- [ ] `:cut-node foo` → the modal ":cut-node takes no arguments".
      Likewise for `:paste-node foo`.
- [ ] Default bindings: `m` on its own does not land directly (it is
      stashed as a chord prefix); only `mc` / `mp` fire.

## `:jump` and `:focus-task`

Programmatic navigation for scripts and power cmdline users.
`:jump <Tab>[:<sub>]` switches the tab/subtab, `:focus-task /a/b/c`
looks up the matching node in the tasks tree and expands the path.

- [ ] `:jump Tasks` → switches to the tasks tab, the subtab is
      unchanged.
- [ ] `:jump Tasks:tree` → tasks tab, subtab tree. Coming from the list
      subtab: the selection is preserved (set_pending_focus).
- [ ] `:jump Tasks:list` likewise.
- [ ] `:jump Tasks:foobar` → the modal ":jump — unknown Tasks sub-view
      'foobar' (list|tree)".
- [ ] `:jump Trackings:condensed` → trackings tab, condensed subtab.
      (Trackings rebuilds via `rebuild_trackings_table`.)
- [ ] `:jump <name-of-a-content-tab>` (case-insensitive) → switches to
      the matching content tab.
- [ ] `:jump doesnotexist` → the modal ":jump — unknown tab
      'doesnotexist'".
- [ ] `:jump` without an argument → the modal ":jump expects one
      argument, e.g. :jump Tasks:tree".

- [ ] In Tasks:tree, `:focus-task /seg1/seg2/...` with an unambiguous
      path chain → the path expands, the cursor parks on the deepest
      node. The default match is a **case-sensitive substring**.
- [ ] `:focus-task /Work` (capital W) no longer hits the `work` task
      (the default is case-sensitive); `:focus-task -i /Work` finds it.
- [ ] `:focus-task -i /…` with mixed case in the segments matches
      anyway, for substring segments as well as `re:` segments.
- [ ] `:focus-task /work/clients/acme/tickets/re:\b42\b` → matches a
      task with "42" in the description, NOT 420 or 421. (Word boundary
      separation across digits.)
- [ ] `:focus-task /…/re:[broken(` (a broken regex) → the modal "invalid
      regex 're:…' — …", the tree is unchanged.
- [ ] `:focus-task -x /…` (an unknown flag) → the modal "unknown flag
      '-x' (only -i is supported)", the tree is unchanged.
- [ ] `:focus-task /unknown` → the modal "no task matching 'unknown' at
      root level", the tree is unchanged.
- [ ] `:focus-task /work/unknown` → the modal "… under 'work'", the tree
      is unchanged.
- [ ] `:focus-task work/x` (without the leading `/`) → the modal
      "expects a /-rooted path …".
- [ ] `:focus-task /` → the modal "path is empty".
- [ ] `:focus-task -i /` → the modal "path is empty" (the flag is
      consumed, the path is empty).
- [ ] `:focus-task /<ambig>` when several root tasks match → the modal
      "'<ambig>' is ambiguous: 'task A', 'task B', …".
- [ ] `:focus-task /…` in the Tasks:list subtab → the modal "only works
      in the Tasks:tree sub-view".
- [ ] `:focus-task /…` from the trackings or a content tab → the modal
      "only works on the Tasks tab".

## `:reload-tasks`

A synchronous refetch of the `task_rows` from the database. Its main
purpose: in a command chain from a script (see the next section), wedge
it between an external `nyd add` (an alias for `nyd tasks do add`) and a
subsequent `:focus-task`, so that the newly created task is seen.

- [ ] In the TUI tasks tab; in a second terminal run `nyd add` with a
      message of your own → the new row is NOT visible yet in the running
      TUI (not even after switching tabs back and forth, because
      `set_active_tab` only reloads while `Idle`). `:reload-tasks` → the
      row appears in the tree immediately (the parent auto-expands if it
      was open before).
- [ ] `:reload-tasks` from the trackings tab → the tasks are reloaded in
      the background, the active tab stays trackings (no auto switch).
- [ ] `:reload-tasks` from a content tab → likewise, no tab switch.
- [ ] `:reload-tasks foo` → the modal "takes no arguments".
- [ ] A tasks filter is active (fuzzy or a saved filter, say) → the
      reload respects the active filter (the same arguments as
      `spawn_load`); new rows that do not satisfy the filter do not show
      up.
- [ ] The database is unreachable during the reload → the modal
      "reload-tasks — …"; the active `task_rows` stay unchanged (no
      wipe).

## `:reload [<Tab>]`

Hard-reloads the active pane of a content tab at its current level —
without an argument the active tab, with one the tab whose name matches
(case-insensitive), without switching to it. Meant for script answers:
a script that wrote into another tab's backend refreshes that tab.

- [ ] `:reload` in a content tab → the active pane reloads at its level
      (inside a drill it stays in the drill), fresh from the adapter
      (no warm cache).
- [ ] In a second terminal create an entry through the CLI for a tab
      that is open in the TUI; from a different tab run
      `:reload <that tab>` → the active tab stays; switching over shows
      the new entry without pressing `r`.
- [ ] `:reload <tab>` for a tab never opened in this session → nothing
      happens (no credential prompt); opening it loads as usual.
- [ ] `:reload KiMaI` → matches the tab case-insensitively.
- [ ] `:reload nope` → the modal "unknown tab 'nope'".
- [ ] `:reload a b` → the modal "takes at most one tab name".
- [ ] An `interactive+commands` script launched through a
      `kitty @ launch` `interactive_command` sees `$NYD_OUTPUT_FILE`
      (via `{env}`); a `:reload` it answers runs after the window closes.

## `:focus-node`

The content-view counterpart to `:focus-task`. It switches to the named
content tab (plus an optional sub-view) and parks the cursor on the first
row whose column matches the pattern. Default: case-sensitive substring;
`-i` folds case; `re:` opts into a regex. Single segment only (drill-down
comes later).

- [ ] From any tab; `:focus-node Taiga:items /ref|acme#42` → the tab
      switches to Taiga, sub-view items, the cursor parks on the row with
      `ref = acme#42`. Subsequent n/N navigation respects the new
      position.
- [ ] `:focus-node Taiga:items /acme#42` (no column hint) → it matches,
      because the pattern occurs in the concatenated label plus fields;
      in case of collisions (with the subject, say) write `ref|...`
      explicitly instead.
- [ ] `:focus-node Taiga:items /id|userstory:4242` → matches via the
      composite_id. (Inconvenient for scripts, because the
      `composite_id` cannot be derived from the ref/slug; but the form is
      supported.)
- [ ] `:focus-node Taiga:items /label|<exact start of the subject>` →
      matches a substring in NodeSummary.label.
- [ ] `:focus-node Taiga:items /ref|re:\bacme#42\b` → a regex with a
      word boundary, does not also match `acme#420`.
- [ ] `:focus-node -i Taiga:items /ref|ACME#42` → case-insensitive,
      matches a row with `ref = acme#42`.
- [ ] `:focus-node Taiga:items /foo|x` (foo exists in no metadata
      column) → the modal "unknown column 'foo' (available: …)", the
      cursor is unchanged.
- [ ] `:focus-node Taiga:items /ref|nope` → the modal "no row matching
      'ref|nope'".
- [ ] `:focus-node Taiga:items /ref|acme` (matches several tickets) →
      the modal "'ref|acme' is ambiguous: 'userstory:1', 'userstory:2',
      …".
- [ ] `:focus-node Taiga:items /a/b` (two segments) → the modal
      "multi-segment drill-down paths are not yet supported".
- [ ] `:focus-node Taiga:items ref|x` (without the leading `/` in the
      path) → the modal "expects a /-rooted path …".
- [ ] `:focus-node Taiga:items /` → the modal "path is empty".
- [ ] `:focus-node Tasks:tree /work` → the modal "…not a content tab"
      (tasks is not a content tab; `:focus-task` applies to tasks).
- [ ] `:focus-node doesnotexist:items /ref|x` → the modal "'…' is not a
      content tab …".
- [ ] `:focus-node Taiga:foobar /ref|x` → the modal "unknown view
      'foobar' for tab 'Taiga' (available: items, notifications)".
- [ ] `:focus-node -x Taiga:items /ref|x` (an unknown flag) → the modal
      "unknown flag '-x' (only -i is supported)".
- [ ] If the items view has never been loaded (`auto_connect: never`):
      `:focus-node Taiga:items /ref|acme#42` finds 0 rows → the modal "no
      row matching …"; the user has to trigger `r` (reload) first.

## CLI `tasks show --path`

Path-based lookup through the **generic** `--path` resolver (D3b-1) on the
adapter instance `tasks` (the former hard-coded `task show` is gone). One
segment per level, matched against child labels by substring (case-folded with
`-i`) or by a `re:` regex; every segment must match exactly one child. On
success the node fields go to stdout (`-o json` for JSON), exit 0.

> ⚠ The generic resolver has different error messages and exit codes than the
> old `task show`. Re-verify these items against the actual behaviour of
> `adapter_cli` (substring vs. `re:`, "ambiguous … list the candidates") at the
> next smoke run and update the expected strings here.

- [ ] `nyd tasks show --path /Work/Clients/Acme/Tickets` → the node fields on
      stdout, exit 0.
- [ ] `nyd tasks show -i --path /work/clients/acme/tickets` → same hit as
      above, exit 0.
- [ ] `nyd tasks show --path '/Inbox/re:^Week \d+$'` → the regex segment
      matches.
- [ ] `nyd tasks show --path /nope` → error (unmatched segment), exit ≠ 0.
- [ ] `nyd tasks show --path /<ambig>` where several children match → error
      listing the candidates, exit ≠ 0.
- [ ] Pipe-friendly: `nyd tasks show --path … -o json | jq -r '.id'` yields a
      valid UUID (smoke test for the JSON schema).

## Script `mode: commands` (script → TUI command relay)

Scripts marked `# mode: commands` write JSON of the form
`{"commands": [...]}` into `$NYD_OUTPUT_FILE` and drive the TUI through it
(e.g. `jump`, `focus-task`, `tag`, …). `interactive+commands` does the same,
except that the script additionally gets the terminal.

- [ ] Background variant: the script writes `{"commands": ["jump Tasks:tree"]}`
      into `$NYD_OUTPUT_FILE`, the tab switches to Tasks:tree.
- [ ] Several commands in a row: a list of `jump Tasks:tree` followed by
      `focus-task /work/foo` → jump, path expand and focus run in order.
- [ ] The script writes nothing → notification "Script finished", no commands
      executed (a no-op rather than an error).
- [ ] The JSON does not parse → modal _"Script output is not valid JSON: …"_.
- [ ] JSON without a `commands` array → modal _"missing `commands` array"_.
- [ ] An entry in `commands` is not a string → modal _"command entry is not a
      string"_, the remaining entries still run.
- [ ] An entry with a leading `:` (`":jump Tasks:tree"`) is accepted just like
      one without.
- [ ] The script exits with a non-zero status → modal _"Script exited with …"_,
      the commands are NOT executed.
- [ ] Forward compatibility: JSON carrying `commands` plus extra keys such as
      `version` and `metadata` is accepted, unknown keys are ignored.
- [ ] Stderr from the script still shows up as a notification.
- [ ] `interactive+commands`: the script runs interactively (the TUI yields the
      terminal); once it finishes, the commands from the detached output file
      are executed.
- [ ] The output file in `/tmp` is gone after the run (cleanup).

## SQ-8 — Postgres-Script-Shortcuts via `query_shortcut` (DB)

Per-table Postgres scripts no longer keep their hotkey in a `.shortcuts.yaml`
next to the script's `.sql`, but in the `query_shortcut` table (scope = the
NodeRef path `postgres/<inst>/<db>/schemas/<schema>/tables/<table>`, name = the
script file stem, shortcut = the chord). Apply-on-chord is symmetric to
Jira/Taiga: a global trigger for as long as the focused pane sits on exactly
that table.

- [ ] **Existing data:** migrate the 6 jira/taiga rows with the `:` separator
      to the NodeRef form using `/`:

  ```sh
  sqlite3 ~/.local/share/not_yet_done/nyd.db \
      "UPDATE query_shortcut SET scope = REPLACE(scope, ':', '/') WHERE scope LIKE '%:%';"
  ```

  Afterwards the Jira/Taiga saved-query hotkeys (`ctrl+i`, `ctrl+m`, `ctrl+w`
  and so on) show up in the tab again as a highlighted apply hint and fire
  their query.

- [ ] Postgres tab → focus one concrete table (drill down into schema `public`
      → cursor on `users`) → `q queries` → an existing script shows `[chord]`
      in the list if it was bound earlier.
- [ ] `Ctrl+e` in the script list → modal "Press a shortcut key" → press a free
      key → notification "Bound shortcut", or nothing. Afterwards a `sqlite3`
      query on `~/.local/share/not_yet_done/nyd.db` selecting scope, name and
      shortcut from `query_shortcut` where the scope starts with `postgres/`
      shows the entry with its NodeRef path.
- [ ] Close the popup, leave the cursor on the same table → press the bound
      chord → the script result opens in the rows split (same behaviour as
      Enter-on-apply from the menu).
- [ ] Same chord, cursor on a DIFFERENT table → the chord is NOT claimed
      (`PostgresTableScriptShortcut` is conditioned on the table NodeRef), the
      key keeps its default behaviour.
- [ ] `d` (delete) in the Q menu on a script with a shortcut → both the file
      AND the `query_shortcut` row are gone (check with sqlite3).
- [ ] Restart the TUI → the bindings survive (persisted in the DB).
- [ ] Filesystem check: after binding and deleting there is NO `.shortcuts.yaml`
      file left in `~/.local/share/not_yet_done/postgres/*/queries/**`.

## Jira multi-hop workflow transitions (TR-1 … TR-7)

Background: the transition picker records every observed workflow edge in the
cache (`jira_workflow_edge`) and enumerates multi-step chains from it, so that
users can go `Ready → In Progress → Done` in a single step without clicking
through the intermediate states one by one.

### Setup

- The backing DB is `~/.local/share/not_yet_done/jira-cache.sqlite`. The
  `jira_workflow_edge` table is created automatically on the first adapter
  start (SeaORM auto-sync).
- Never reset the cache by hand — the hop limit is 4, and self-loops are
  recorded but not traversed.

### Smoke (cold start, empty cache)

- [ ] Empty the table before starting the TUI: a `sqlite3` call on
      `~/.local/share/not_yet_done/jira-cache.sqlite` running
      `DELETE FROM jira_workflow_edge;`.
- [ ] Open the transition picker on a Jira issue → the options match exactly
      the direct transitions. The label is just the target status, no `*` (all
      of them are direct). No duplicate entry when two transitions lead to the
      same status — the first one wins.
- [ ] Close the picker → the DB holds edges for the current status: select
      `from_status_name`, `transition_name` and `to_status_name` from
      `jira_workflow_edge`.

### Smoke (the snowball grows, multi-hop appears)

- [ ] Open an issue in status `Ready` → picker → direct transitions (no `*`).
- [ ] Open other issues in `In Progress` and in `Review`, open the picker once
      on each, then press Esc (do not transition!).
- [ ] Back on the first issue → picker → an entry `Done*` (or similar) now
      shows up as well, reachable via multi-hop. The `*` marks "not direct";
      the intermediate states are NOT part of the label any more.
- [ ] If there is both a direct transition to `Done` and a multi-hop chain to
      `Done`, only a single entry `Done` appears (without `*`) — the direct
      path wins.

### Smoke (chain success)

- [ ] Picker → pick a multi-hop entry (e.g. a 2-hop one) → Enter.
- [ ] Status bar: `<KEY> → <final status>`.
- [ ] The issue detail shows the final status; the Jira web UI confirms that
      both transitions ran.

### Smoke (chain failure with refresh)

- [ ] Construct a workflow with a `required field` on the second hop (e.g. the
      transition demands `resolution`). Reset the test issue to the starting
      status.
- [ ] Picker → pick a multi-hop entry that contains the required-field hop →
      Enter.
- [ ] Status bar: "Chain stopped at step 2/3 (now in \<intermediate status\>)"
      followed by the Jira error body.
- [ ] The issue detail in the TUI shows the current intermediate status (hop 1
      persisted successfully, hop 2 aborted) — not the original starting
      status.

### Smoke (picker hint bar)

- [ ] Open any picker action (`transition`, or another one such as the Postgres
      cell picker if it exists) → the hint bar in the popup footer shows an
      apply hint for Enter and a close hint for Esc.
- [ ] In the detail pane: the style matches the other menu hints (query menu,
      tag menu). No doubled styling, no broken layout.

### Edge cases

- [ ] An issue key without a `-` (should not happen, but in case the test
      config is broken): recording aborts silently, the direct picker keeps
      working.
- [ ] `db.url` in the Jira adapter YAML set to `none` or empty: recording is a
      no-op, the picker only shows direct transitions, no crash.
- [ ] A self-loop transition in the workflow (e.g. `To Do → To Do` for
      attaching a file): it is written as an edge, but NOT offered as a path
      option.

## SearchablePopup — intrinsic navigation (SP-1 … SP-7)

Background: `SearchablePopup` now carries its own set of bindings for `next`,
`prev`, `backspace`, `cursor_left` and `cursor_right` (the `PopupAction` enum,
configurable under `popup:` in `tui.yaml`, defaulting to `ctrl+j`, `ctrl+k`,
`backspace`, `left` and `right` plus the arrow keys as a secondary binding for
`Next`/`Prev`). The intrinsic hints appear in the hint bar automatically — the
transition picker thus matches QueryMenu, TagMenu and ScriptMenu both visually
and functionally.

### Smoke (the transition picker gains visible navigation)

- [ ] Select a Jira issue with ≥3 available transitions, open the picker (the
      adapter's `Action` trigger, e.g. `t`).
- [ ] The hint bar at the bottom edge of the popup shows next, prev, apply and
      close hints (icons come from the `key_icons` map; `↓`/`↑` for the arrows,
      possibly with `ctrl+j` after a slash).
- [ ] Arrow up/down AND `Ctrl+J`/`Ctrl+K` both navigate.
- [ ] Typing filters the list; `Backspace` adds an erase hint (only while the
      query is non-empty).

### Smoke (other pickers unchanged)

- [ ] QueryMenu (`q` on Trackings/Tasks/Content) — the hint bar now shows
      `next`/`prev` in front of the existing hints (apply, edit, shortcut,
      delete, close).
- [ ] TagMenu (`:tag`), ScriptMenu (`:script`) and the `gl` link popup behave
      the same: arrows and `Ctrl+J`/`Ctrl+K` work, the hint bar shows them.
- [ ] The `:config` picker still works: typing filters, arrow navigation, Enter
      opens the file.

### Smoke (custom bindings via tui.yaml)

- [ ] In `~/.config/not-yet-done/tui.yaml` set `next: ctrl+n` and
      `prev: ctrl+p` under `keybindings.popup:`.
- [ ] Restart the TUI (or `:config` → tui.yaml → save → granular reload).
- [ ] The transition picker now shows `^N next  ^P prev …` and exactly those
      keys navigate.

## Node actions live in `actions:` (NA-1 … NA-6)

Background: the `shortcuts:` map is gone. A level binds an adapter action
through the same `actions:` list as everything else, with `type: node` as the
default — so `- { key: d, id: delete }` is a complete entry. `name:` is
optional and falls back to the label the adapter reports for that id.

- [ ] **NA-1 — the migrated keys still fire.** In each of jira, taiga, tasks,
      trackings, stoat, postgres, sqlite: the keys that used to sit in
      `shortcuts:` do exactly what they did before (`d` delete, `s`
      toggle-tracking, `X`/`e` on script rows, `C`/`P` channel cut/paste).
- [ ] **NA-2 — the label comes from the adapter.** An entry without `name:`
      shows the adapter's own label in the action/status bar and in `Ctrl+Y`,
      not the raw id. Adding `name:` to that entry overrides it for this level
      only.
- [ ] **NA-3 — `target: parent`.** `Q` in a rows pane opens the SQL editor of
      the parent table; at the un-drilled root (no parent) the binding is
      simply absent instead of erroring.
- [ ] **NA-4 — `force: true` at runtime, not just at load.** Postgres/SQLite:
      `Q` on a table row opens the adapter's SQL editor, **not** the built-in
      query editor. Remove the `force: true` → the tab goes into the broken
      state with the collision named. (Regression bait: `force` used to be
      honoured by the validator alone, so the built-in still won at runtime.)
- [ ] **NA-5 — a subtab key cannot be forced away.** Give a level
      `- { key: <k>, id: … , force: true }` where `<k>` is a subtab switch key
      of the same tab → still a load-time conflict, because that claim covers
      the whole tab. Only a different key fixes it.
- [ ] **NA-6 — `Ctrl+Y` rebinds a node action in place.** Put the cursor on a
      migrated entry, assign a free key → the YAML line keeps its `id:` and its
      trailing comment, only `key:` changes. Rebind an adapter action that the
      level does not mention yet → a new `- { key: …, id: … }` line is appended
      to that level's `actions:`, the surrounding comments untouched.

## Shortcut Hints (SH-1 … SH-7)

Background: YAML node actions (e.g. `- { key: a, id: add }`,
`- { key: Q, id: edit_sql, target: parent }`) are rendered as action-bar or
status-bar hints for
the currently selected row. The hints are row-specific and come from the
`Node::actions()` lookup per `node_id`, fetched asynchronously and cached. Free
of races because the cache key is the `node_id`.

### Smoke (Postgres — database subtab in tree mode)

- [ ] Postgres tab → subtab `5` (database) → move the cursor up and down in
      tree mode. Cursor on a DB-scripts group row → the action bar shows
      `a: add`.
- [ ] Tree-expand the scripts group (`l`/`Enter`) → cursor on an individual
      DB-script leaf → the action bar shows `X: execute`, `e: edit`,
      `d: delete` — `a: add` is NOT visible any more (the leaf has no `add` in
      `actions()`).
- [ ] First cursor move onto a new row: the hints may be missing briefly and
      appear as soon as the adapter response arrives (a few ms at most). On the
      second visit to the same row they are there immediately (cache hit).

### Smoke (rows view with a `parent:` shortcut)

- [ ] Postgres tab → pick a table → open the rows view. The action bar shows
      `Q: edit sql` (from the ViewDef shortcut `Q: parent:edit_sql`), resolved
      through the parent table node. Move the cursor within the row list → the
      hint stays stable (the target is the parent, not the current row).

### Smoke (cache invalidation on reload)

- [ ] On a row with existing hints (e.g. a DB-script leaf with `x e d` visible)
      → `r` (reload) → the list is reloaded, the hints are fetched again for
      the now-selected row and reappear.

### Regression bait

- [ ] Repeated fast cursor movement up and down across different rows: no
      duplicate fetches, no stale hints from an older row (cache key =
      `node_id`, pending requests deduplicated).
- [ ] Jira issue list: as the cursor moves between issues, the shortcut hints
      of each row always belong to that row's own `actions()` (no issue shows
      its neighbour's hints).

## EIP — edit-in-place for DB scripts

The ChildDef flag `editor_in_place: true` puts the editor's temp file into the
target directory instead of `$TMPDIR`, so that language servers (e.g.
`postgres-language-server`) find the project context.

**Setup**: place an empty or arbitrary `postgres-language-server.jsonc` under
`<instance_data_dir>/db_scripts/<db>/`.

- [ ] Open the DB scripts tree, edit a script with `e` → the vim/`$EDITOR`
      status line shows a path **inside** the `db_scripts/<db>/` directory,
      prefixed `.nyd_tmp_…` and suffixed `.sql` (not `/tmp/…`).
- [ ] After `:w` and `:q` the `.nyd_tmp_…` temp file in the directory is gone
      and the real script carries the written content.
- [ ] The `postgres-language-server.jsonc` next to the scripts takes effect for
      the edit session (LSP diagnostics / hover, depending on the server
      setup).
- [ ] With `editor_in_place: false` (or the default) the temp file lands in
      `/tmp/…` again.
- [ ] Edit a `.py` or `.md` script: the temp-file suffix picks up the real
      extension (`.nyd_tmp_xyz.py`), no SQL template is inserted.
- [ ] Kill the TUI hard in the middle of an edit session → the `.nyd_tmp_…`
      file stays behind in the directory (the prefix marks it clearly as junk;
      it can be removed by hand).

## AE — adapter child-process environment

The trait method `ContentAdapter::child_process_env(node) -> HashMap<String,String>`
is queried when editor and script child processes are spawned; the TUI passes
the content on opaquely via `Command::envs(...)`. The Postgres adapter supplies
`PGHOST`, `PGPORT`, `PGUSER`, `PGPASSWORD`, `PGDATABASE` and `PGSSLMODE`.

**Setup**: an active Postgres adapter with `auto_connect: startup` (auto
warm-up); `transport.mode: ssh_tunnel` is the interesting case. In nvim,
`postgres_lsp` active according to `:LspInfo`. The jsonc next to the scripts
may only contain the schema line — remove all `db` keys.

- [ ] Press `e` (edit) on a `postgres:db_script` node — nvim opens the buffer
      in `db_scripts/<db>/` and `postgres-language-server` starts cleanly (in
      the logs: no "pool timed out").
- [ ] Type `SELECT * FROM ` in the buffer → a completion popup with the real
      tables and columns of the NodeRef's database. Compare before and after:
      without the adapter env (e.g. `disableConnection: true` in the jsonc)
      v0.25 returns 0 items.
- [ ] In a shell terminal inside the editor: `env | grep ^PG` shows the five
      or more variables (do not paste the value of `PGPASSWORD` into the
      repo!).
- [ ] Adapter offline (status bar `Disconnected`): `e` still opens, the LSP
      starts without a DB connection and offers 0 completions (gracefully, no
      error message).
- [ ] Run `:script` on a table node in the Postgres tab: a `python3` heredoc
      can read `os.environ["PGPASSWORD"]` (e.g. the script writes a list of the
      `PG*` variables to `$NYD_OUTPUT_FILE`). The adapter env must not
      overwrite `NYD_OUTPUT_FILE` — the adapter's `PG*` variables are applied
      before the `NYD_*` ones.
- [ ] `:script` in the Tasks tab: empty env, no `PG*` (no regression — task
      scripts still see only the old variables).
- [ ] `:script` in the Trackings tab: the same, empty env.
- [ ] Kill the tunnel by hand (on the SSH bastion) and issue a query in the TUI
      → tear-down plus reconnect; the next editor start on a DB script has
      `PGPORT` set to the new local port, not the old one.

## Confluence adapter (CF-3 … CF-16)

Background: the Confluence Server/DC adapter mirrors the Jira and Taiga
architecture — `confluence:space` as the root, `confluence:page` recursively
below it, plus `confluence:attachment` and `confluence:comment` as leaf
branches on every page. All actions are bound through the adapter-side
`actions_for_type`; the view YAML entries are documentation.

### Setup

- `~/.config/not_yet_done/views/confluence-adapter.yaml` with the path to the
  cookie script (`auth.bindings[].provider.script`). The script writes a single
  line `JSESSIONID=...; crowd.token_key=...; atlassian.xsrf.token=...` to
  stdout.
- `~/.config/not_yet_done/views/confluence.yaml` (example:
  [`docs/examples/views/confluence.yaml`](examples/views/confluence.yaml)).
- Saved-queries directory:
  `<XDG_DATA_HOME>/not_yet_done/confluence/<instance_id>/queries/`. Optional
  seed:
  [`docs/examples/views/saved/confluence/recent-pages.yaml`](examples/views/saved/confluence/recent-pages.yaml).
- Start the TUI → tab `Confluence` (default subtab `spaces`); with
  `auto_connect: never` nothing loads automatically, `r` triggers the first
  fetch.

### CF-3 — spaces

- [ ] `r` on `spaces` → a list of all spaces; the `Key`, `Name` and `Type`
      columns are filled; cursor navigation with `j`/`k` works.
- [ ] The `f` fuzzy and `/` search actions filter on `Key` and `Name`.
- [ ] `o` on a space row opens the space in the browser (webui).

### CF-4 — pages (recursive)

- [ ] Enter on a space row → the top-level pages expand inline; the tree
      markers (`▼`/`▶`) are visible.
- [ ] Enter on a page row → child pages, attachments and comments appear as
      three branches.
- [ ] Drilling deep (3+ levels) stays consistent — the same recursive
      `ChildDef` at every level.

### CF-5 — preview pane (body.storage)

- [ ] `p` on a page row → the preview pane appears in a horizontal split
      (50/50) and shows `body.storage` (XHTML).
- [ ] First `p` toggle: noticeable latency (lazy fetch of
      `GET /content/{id}?expand=body.storage,...`); second toggle: instant
      (cache).
- [ ] `p` again → the preview closes.

### CF-6 — attachments

- [ ] Drill into a page → the `attachments` branch shows file name, author,
      size, MIME type and creation date.
- [ ] `d` on an attachment → download into a temp dir plus `xdg-open` opens the
      file.
- [ ] A second `d` on the same attachment: no re-fetch (cached by id), opens
      immediately.

### CF-7 — comments (read-only)

- [ ] The `comments` branch shows author, creation date and a body excerpt.
- [ ] `p` toggles the body preview; **no** second HTTP call (the body rides
      along on `list_comments` with `expand=body.storage,version`).

### CF-8 — CQL search

- [ ] Open the `search` subtab → the default CQL from the YAML
      (`type = page AND lastModified > now("-7d") ...`) shows hits.
- [ ] `q` opens the saved-queries menu; the `recent-pages` seed shows up. Enter
      applies it; `Ctrl+f` binds a chord shortcut (persisted in
      `query_shortcut`).
- [ ] `:query new <name>` → the editor opens; type CQL, save → it appears in
      the `q` menu.
- [ ] `:query delete <name>` removes both the file and the DB shortcut.
- [ ] Drilling into a search hit opens the same three branches (pages,
      attachments, comments) as via `spaces`.

### CF-9 — edit page plus 3-way merge

- [ ] `e` on a page → `$EDITOR` opens with a `title:` header carrying the
      **real title** on line 1 (not the page id!), a blank line, then the
      pretty-printed `body.storage` (xmllint).
- [ ] Change the body trivially (e.g. insert a new paragraph), save, close the
      editor → banner `Updated page <Title> (v <n+1>)`.
- [ ] **The tree row after saving** still shows the **real title**, not the
      page id (regression guard: the post-edit row patch re-resolved the row
      via `get_by_id`, whose stub set the title to the id → the row showed the
      id until the next full tree reload; `get_by_id` now hydrates the title
      from the server).
- [ ] Confluence web: the new version appears, the body is correct, the
      **title is unchanged** (regression guard: a body-only edit used to write
      the page id back as the new title).
- [ ] **Rename**: change only the `title:` line, leave the body as it is, save
      → the page has the new name in the Confluence web UI; no no-changes
      short-circuit.
- [ ] **Disjoint merge**: before saving in the editor, change the page upstream
      in the Confluence web UI (a different spot than the edits in the buffer).
      Save → 409 → auto-merge → a banner reporting that the change was merged
      on top of version `<m>`; both changes are in the final version.
- [ ] **Conflicting merge**: change the same spot upstream before saving. Save
      → 409 → the buffer reopens with `<<<<<<< ours` / `>>>>>>> theirs` markers
      plus the banner `Merge conflict — resolve and save again`. Resolve the
      markers by hand, save → the update goes through.
- [ ] Parse error in the buffer (e.g. delete the title line) → reopen with an
      error banner, no PUT.

### CF-10 — create page

- [ ] `a` on a space row → an editor with a `title:` header and an empty
      `<p></p>` body. Set the title, save → a new top-level page in this space
      (banner with the new id); a reload shows it under the space.
- [ ] `a` on a page row → the same, a new child page below this page (a reload
      shows it as a child).
- [ ] Leave the title empty → reopen with a parse error.

### CF-11 — delete page (trash)

- [ ] `Shift+D` on a page → confirmation popup `Delete '<title>'? y/n` (or
      Enter/Esc).
- [ ] `y`/Enter → the page disappears from the list; the Confluence web trash
      contains it; restoring from the web UI works.
- [ ] `n`/Esc → the page stays; no request is fired.

### CF-12 — comments CRUD

- [ ] `c` on a page → an empty XHTML editor; enter a body, save → the new
      comment appears in the `comments` branch (force a reload with `r` on the
      page).
- [ ] `e` on a comment → a buffer with the body, modify it, save → banner
      `Updated comment`; the body is updated in the listing.
- [ ] **Comment 409**: edit the same comment in the web UI in parallel → reopen
      with an error banner (no 3-way merge — rewrite by hand and save again).
- [ ] `Shift+D` on a comment → the generic `ConfirmDeleteContentNode` popup →
      Enter deletes; the comment disappears.

### CF-13 — attachment upload

- [ ] `Shift+A` on a page → the file picker opens.
- [ ] Multi-select: pick 2–3 small test files (invented data, no real customer
      files!) → save → banner `Uploaded N attachment(s) to page <Title>`.
- [ ] The page's `attachments` branch (after `r`) lists all uploaded files; `d`
      opens them correctly.
- [ ] Select one unreadable and one readable file → the error banner names the
      failing path explicitly; the readable file is uploaded anyway
      (`uploaded 1/2; failures: ...`).

### CF-14 — clone page

- [ ] `y` on a page → the editor opens with the title set to the original
      followed by `(Clone)`, plus the pretty-printed body.
- [ ] Save without changing anything → a new page under the same parent (or as
      a top-level page, if the source was top-level) in the same space; banner
      `Cloned page <orig> → <new> (id ...)`.
- [ ] Title suffix stacking: `y` on the page just cloned → the title keeps the
      single `(Clone)` suffix (no doubled suffix).
- [ ] Edit the body before saving → the new page carries the edited body, not
      the original one.
- [ ] Parse error (delete the title line) → reopen with a banner; no POST is
      fired.

### CF bugfix 2026-06-02 — pages in a space render empty (tree_label alignment)

Symptom: expanding a space with `tree_label: name` → ~50 empty rows below the
space row, even though the `/content/page` response carries full `title`
fields. Root cause: the tree renderer
(`content_view.rs::build_tree_data_rows`) only paints the label cell for a row
when that row level's `tree_label` matches a `col.key` of the **active** column
set — and otherwise leaves every cell of a non-active-depth row empty. The
space level had `tree_label: name`, the page level `tree_label: title` → no
match → empty page rows.

Fix: the page level in `confluence.yaml` (user config and repo example) was
switched to `tree_label: name`, and the page column `key: title` became
`key: name` (the display header stays "Title" via `label:`). 115 tests green.

- [ ] Space whitelist active with two real keys (see the user config), leave
      the cursor on the first space row, `o` to expand → the pages appear with
      correct titles (not empty).
- [ ] Move the cursor onto a page row → `active_depth=1`, the header switches
      to "Title | ID", other spaces show empty (by design, see the
      convention).
- [ ] Recursive: drill into a page that has sub-pages → the sub-pages are named
      correctly as well (no regression against the recursive ChildDef).

### CF bugfix 2026-06-02 — spaces show all pages instead of the top level

Symptom: expanding a space → ~50 pages from the whole space instead of only the
direct children of the space homepage as shown in the Confluence "tree browser"
of the web UI. Root cause: `/rest/api/space/{KEY}/content/page` defaults to
`depth=all`, i.e. _every_ page in the space — not the tree-browser list.

Fix: `/rest/api/space?expand=homepage` now pulls the homepage id along per
space and `SpaceMeta::homepage_id` stores it. When a space is expanded the
adapter calls `list_child_pages(homepage_id, ...)` instead of
`list_top_pages(space_key, ...)`. The lookup path (the `get_by_id` synthesizer)
fetches `/space/{KEY}?expand=homepage` lazily on the first `list()` via a
`OnceCell`. If Confluence exposes no homepage (legacy or restricted), the
listing API returns an empty page list rather than falling back to all pages.

- [ ] Space whitelist active; open a known space with the tree-browser sidebar
      in the Confluence web UI → compare the number and titles of the pages
      visible there against the expanded list in the TUI (they should match
      1:1, ordered by `position`).
- [ ] Reload (`r`) on a space row → the pages still appear correctly (cache
      path).
- [ ] Direct lookup path: after `:focus-node` or a cross-tab link onto a space
      → the first expand does not hang (the `OnceCell` fetches the homepage
      transparently), the page list matches the web UI.

### CF bugfix 2026-06-02 — column order: the tree column comes first

YAML reorder in the `spaces` view: `name` (the tree label) now comes first,
`key` and `type` trail it. Convention for tree-mode views: the column carrying
the tree belongs at position 1, otherwise the tree indent only starts after the
narrow trailing columns.

- [ ] The spaces subtab shows the tree indent and the space name first on the
      left, with `Key` and `Type` to their right.

### CF-16 — spaces whitelist (`space_keys`)

- [ ] `confluence-adapter.yaml` without `space_keys:` → the spaces subtab lists
      every readable space as before (regression check).
- [ ] `space_keys: [BBB, AAA]` with two real keys whose desired UI order is
      **not** alphabetical → the spaces subtab shows only BBB and AAA, in
      exactly that order (BBB first).
- [ ] `space_keys: [GOOD, NOPE_TYPO]` → the spaces subtab shows only GOOD; no
      error banner, no crash (silent drop verified).
- [ ] With `space_keys:` set: `r` (reload) in the spaces subtab → no pagination
      affordances are visible (no `has_next`), the listing shows only the
      whitelisted spaces.
- [ ] Drill down into a whitelisted space → pages, attachments and comments
      work just as they do without the whitelist (the recursive ChildDef is
      unaffected).

### CT-1..CT-11 — tree find (`/` in the spaces tab)

Prerequisite: the spaces subtab loaded with ≥2 spaces holding several pages
(at least one of them nested ≥2 levels deep). With `space_keys:` set, only
whitelisted spaces may show up.

- [ ] `/` opens the input line with the prompt "Search pages" and a `?` prefix.
      Typing does not change the display (no local filter).
- [ ] Enter with a non-trivial term → toast
      `Tree find "q": N hits — n/N to navigate`. The status bar shows
      `n/N  Tree find "q": 1/N`.
- [ ] The tree expands automatically down to the first hit, with the cursor on
      it.
- [ ] `n` jumps to the next hit in tree order (the same space first, then the
      next space entry from the YAML); ancestors are loaded lazily when needed
      (a brief flicker is fine).
- [ ] `N` jumps back (wrapping around at the start and the end).
- [ ] The status-bar counter updates on every jump (`1/47`, `2/47`, …).
- [ ] When the server has more hits than the cap (100), the counter shows
      `, truncated` and the toast reports `truncated`.
- [ ] Esc on the empty input line closes it without a cache.
- [ ] Esc on a filled input line before Enter: clears the cache (n/N falls back
      to the local `/`).
- [ ] `r` (reload) clears the tree-find cache. The status-bar hint disappears,
      n/N is the local `/` again.
- [ ] Another `/` with a different query: the old cache is gone and the new
      search starts cleanly (no mix of old and new hits).
- [ ] With `space_keys:` set: tree find finds no pages from whitelisted-out
      spaces (the server filters via an injected `space in (...)`).
- [ ] While a tree find is active, manual expanding and collapsing in spaces is
      still possible; the cache survives those UI interactions.
- [ ] `f` (the local `fuzzy_filter`) is unchanged and filters only the already
      visible space rows (not pages).

### CT-12 — SpaceNode → top-level pages (instead of homepage children)

Prerequisite: the spaces subtab with ≥1 space whose homepage and/or top-level
pages are nested several levels deep.

- [ ] Drill into a space → level 1 no longer shows just the homepage children
      but all top-level pages of the space (including the homepage itself).
- [ ] Tree find (`/`) for a page ≥2 levels below the homepage → expands cleanly
      down to the page (no more complaint that the hit's ancestor at depth 1 is
      not among the loaded children).
- [ ] `o` (open in browser) on the homepage row opens the homepage URL.
- [ ] `a` on a space row still creates a top-level page; `a` on the homepage
      row creates a child below the homepage (the previous behaviour,
      unchanged).
- [ ] Spaces without recognisable top-level pages (an edge case) return an
      empty list rather than an error.

### CT-13 — the tree-find walker stays "settled" after a hit

Prerequisite: tree find active on spaces (`type: tree_find` in the view YAML).
Searched with `/` at least once beforehand and jumped to a hit.

- [ ] After jumping to a hit, move the cursor elsewhere with `j`/`k`, then
      press Enter on another, collapsed node (loading its children) → the
      cursor stays on the opened node and does NOT jump back to the last search
      result.
- [ ] `n`/`N` still moves back and forth between the hits (so settled is reset
      correctly by next/prev).
- [ ] A new search with `/` (opening the search input again) behaves as always:
      the first hit is jumped to.

### CT-14 — tree find only offers hits the query leaves visible

The search used to run against the adapter's whole universe while every tree
level was filtered by the active query, so hits the query hides stranded the
expand walk ("Tree find: Hit's ancestor '…' at depth 3 not in loaded
children") and had to be stepped past with `n` by hand.

Prerequisite (tasks tab): a task whose text also occurs in **deleted** tasks —
create one, duplicate it, delete the duplicate. The default query
`[deleted, =, false]` hides the duplicate.

- [ ] `/` for that text in the tasks tree → the status bar reports only the
      hits that are actually in the tree (the deleted duplicate is not
      counted) and the cursor lands on the live task **without** pressing `n`.
- [ ] Replace the query with `[deleted, =, true]` (`q`), search again → now
      exactly the deleted ones are found and reachable; the live task is not
      offered.
- [ ] Drop the `deleted` clause entirely → both are found, `n`/`N` steps
      through all of them.
- [ ] The scripted jump keeps working: `:tree-find "Tasks" id:<uuid>` on a
      **visible** task jumps to it; on a task the current query hides it
      reports no match instead of stalling on an unreachable hit.
- [ ] Confluence (an adapter that does not filter its levels by the view
      query) is unchanged: tree find still finds pages across the whitelisted
      spaces regardless of the active query.
- [ ] Unreachable hits are skipped, not dead ends: with a fuzzy filter (`f`)
      active that hides a hit's row, `n` walks on to the next reachable hit;
      the status bar appends "N unreachable". Only when no hit at all is
      reachable does the message appear — and it names the count
      ("none of the N hits is reachable…") rather than one id.

### RD-1 — render-loop dirty gating (CPU while idle)

See `docs/decisions/0001-render-loop-dirty-gating.md`.

- [ ] Leave the app open and do nothing (no key, no active tracking):
      `top`/`htop` shows the process CPU near 0 % (before: a constantly
      noticeable load from the 60 fps repaint).
- [ ] Typing and navigating feel as immediate as before — no input latency
      (keys trigger a redraw at once).
- [ ] Async load (e.g. loading a large content listing, a Taiga/Jira reload):
      the result appears practically instantly (≤ ~200 ms), spinners and
      banners update smoothly.
- [ ] **The busy-banner counter runs:** start a query with
      `query_timeout_secs` (Postgres), or use a slow connection — the
      "…(Ns/…)" counter in the banner ticks up every second **without** any
      further input (it does not freeze).
- [ ] **Active tracking:** start a tracking → the duration column keeps
      updating (adaptive interval), yet the app stays quiet while idle.
- [ ] Open the editor (`e`), `:w` (live apply, if active), close → returning
      renders cleanly right away; a detached script (`x`) delivers its result
      when it finishes, without stalling.

### RD-2 — render loop 1b (event-driven `select!` loop)

See `docs/decisions/0001-render-loop-dirty-gating.md` (§1b). Replaces the
200 ms polling loop; idle is now parked instead of periodically awake.
**Focus: no regression in the stdin hand-over and in the time-driven parts.**

- [ ] **Real idle:** app open, nothing happening → CPU 0 %. Tracing the process
      with `strace` for `poll` and `read` (or with `perf`) shows **no**
      periodic 200 ms wake-ups any more, as long as no tracking, banner or
      editor is alive.
- [ ] **Key latency:** typing and navigating react instantly — no regression
      against 1a.
- [ ] **An async push wakes the loop instantly:** load a large content listing
      → the result appears without perceptible delay (no longer tied to the
      200 ms grid).
- [ ] **Inline editor stdin hand-over:** `e` → the editor receives **every**
      keystroke (no swallowed first character), typing is smooth; on closing,
      the TUI returns cleanly and the first key afterwards takes effect
      immediately.
- [ ] **Detached/launch editor with `:w` live apply:** leave the editor (launch
      mode) open and save inside it → the live reload still fires;
      `.done`/closing → the commit runs and the return renders.
- [ ] **Reopen on a validation error:** provoke a commit that fails → the
      editor opens again with the error buffer, stdin belongs to the editor
      again (no swallowed keys).
- [ ] **Interactive script (`x`):** the script takes over the terminal fully
      and receives input; "Press any key" and the return work.
- [ ] **The busy-banner second** and **active tracking** tick up per second /
      adaptively as under RD-1 — and as soon as they end, the app returns to
      real idle (the ticker is disarmed).
- [ ] **Resize:** enlarge and shrink the terminal window → an immediate,
      correct repaint (not "only on the next key").
- [ ] **Quit:** `q`/`:q` exits promptly.

### Real-data sweep

- [ ] Before every commit, grep the staged diff case-insensitively for your
      company name, its short form, `atlassian.net` and real JSESSIONID
      snippets — the result must be empty. (Substitute your actual company
      name, its short form and your internal host patterns; those patterns
      themselves do **not** belong in the repo.) Example hosts are
      `wiki.example.invalid`, example cookies `JSESSIONID=synthetic`, space
      keys `DEMO`.

## Stoat adapter (phase 0 — foundation)

Connection only: login, discovery, gateway (WS) and status mirroring. **No
tree yet** — `list()` returns empty; phase 1 fills it. Tested manually against
the private test instance (credentials **outside** the repo, the `username`
field carries the email address). Prerequisite: `stoat-adapter.yaml` and
`stoat.yaml` in `~/.config/not_yet_done/views/` (templates under
`docs/examples/views/`), with the real base domain filled in.

- [ ] **Discovery and login:** open the Stoat tab → banner `Connecting…`; if
      credentials are needed, the `NeedsCreds` form appears (field `username` =
      email, plus `password`). After submitting, the login goes through.
- [ ] **Ready:** after a successful WS `Authenticate` and `Ready`, the banner
      switches to `Ready`. The tree is empty (phase 0) — that is correct.
- [ ] **Wrong credentials:** use a deliberately wrong password → the login
      fails, the banner shows `Failed{reason}` with a readable message; a
      retry (`r`, or entering the credentials again) is possible.
- [ ] **Token persistence:** quit and restart the TUI → no second credential
      prompt (the session token is reused from SQLite), the banner goes
      straight from `Connecting` to `Ready`.
- [ ] **Heartbeat and idle:** leave the tab open (no input) → the connection
      stays up (a ping every 20 s); no idle-CPU regression (cf. RD-2 — the
      gateway task sleeps between pings).
- [ ] **Reconnect:** disconnect the network briefly (e.g. toggle Wi-Fi) → the
      banner falls back to `Connecting…` and returns to `Ready` automatically
      once the network is back (backoff ≤ 30 s).
- [ ] **MFA account:** (if available) log in with an MFA account → a clear
      "MFA not supported" error message instead of a hang.
- [ ] **Clean shutdown:** `:q` exits promptly; the gateway task is aborted when
      the adapter is dropped (no lingering process or socket).
- [ ] **Real-data sweep:** no real instance domain, email address or token in
      the repo (the templates use `chat.example.org`).

## Stoat adapter (phase 1 — read-only tree)

Browsing and reading. Builds on phase 0 (login, gateway and `Ready` must be
green). The structure (servers and channels) comes from the WS `Ready`
snapshot, message bodies are pulled over REST. **No live push** — after
connecting, press `r` if necessary so that the tree shows the freshly arrived
`Ready` state.

- [ ] **Server list:** after `Ready` (and possibly `r`), the `chats` view lists
      the servers. An empty tree right after logging in means `Ready` has not
      arrived yet — press `r`.
- [ ] **Channels:** drill into a server (`Enter`/`c`) → the text channels in
      server order. Voice channels appear but cannot be expanded (no content).
- [ ] **Messages:** drill into a text channel → the last ≤ 50 messages, **the
      newest at the bottom**. Columns: author, time, message.
- [ ] **Author resolution:** the author column shows user names (not raw IDs) —
      including for authors who were not in the `Ready` snapshot (they arrive
      via `include_users`).
- [ ] **Timestamps:** the time column shows date and time (decoded from the
      message ULID), plausibly ascending downwards.
- [ ] **Preview:** `p` on a message → the preview pane shows the full message
      body (multi-line correctly; the table row stays single-line).
- [ ] **DMs (optional):** a second view with `stoat:channel` at the top level
      (a commented-out example in `stoat.yaml`) lists direct and group messages
      instead of servers.
- [ ] **A deliberate phase-1 limit:** very long channels show only the newest
      ~50 messages; backfilling older ones comes later (cursor pagination).
      Not a bug.
- [ ] **Real-data sweep:** no real channel, message or user data in the repo
      (tests and fixtures use invented IDs).

## Stoat adapter (phase 2 — live layer)

Out-of-band updates without a manual `r`. Builds on phase 1. Requires a second
client (web or mobile) or a helper to post messages into a channel while the
TUI is open.

- [ ] **Auto-populate:** open the tab fresh. As soon as the banner reaches
      `Ready`, the server tree fills **by itself** — **without** `r`. (Phase 1
      still needed a manual reload here.)
- [ ] **Live message:** keep a text channel open in the TUI (message level).
      Post a message into **exactly that** channel from outside → it appears at
      the bottom within ~1 s, without a keystroke.
- [ ] **No foreign reload:** keep channel A open and post a message into
      channel B → A does **not** reload (no flicker, no cursor jump). Only the
      open channel level reacts.
- [ ] **Edit, delete, reaction:** edit, delete or react to a visible message
      from outside → the open channel level mirrors the change after a reload.
- [ ] **Reconnect resync:** disconnect the network briefly (or provoke a
      gateway disconnect) → banner `Connecting`, then `Ready`; afterwards the
      tree shows the current state again, without `r`.
- [ ] **Known cursor reset:** on a live reload the cursor jumps back to the
      default (it does not "stay at the reading position") — expected phase-2
      behaviour, not a bug.
- [ ] **A deliberate structural limit:** a **newly created or renamed** channel
      only appears after a reconnect (a fresh `Ready`), not immediately —
      structural live events are not wired up yet. Not a bug.
- [ ] **Idle CPU:** tab open, no activity → the CPU stays around 0 % (render
      loop 1b parks; invalidations only wake it on a real event).

## Stoat adapter (phase 2.1 — categories and tree)

The flat drill-down view has been replaced by a tree view:
`server → (category | uncategorised channel) → channel → messages`.

- [ ] **Tree instead of flat:** open the tab → the servers stand there as tree
      roots (indent and glyph). Enter/→ on a server expands **inline** into its
      categories **and** its uncategorised channels (no tab switch).
- [ ] **Order:** below a server the **uncategorised channels come first**, then
      the categories.
- [ ] **Expand a category:** Enter/→ on a category shows its channels inline
      one level deeper.
- [ ] **A channel drills into messages:** Enter on a channel (whether under a
      category or directly under the server) opens the **flat message list**;
      back/← returns to the same spot in the tree.
- [ ] **Completeness:** the uncategorised channels plus all category channels
      together cover every channel of the server — nothing missing, nothing
      duplicated.
- [ ] **A server without categories:** a server that has no categories shows
      all of its channels directly as uncategorised (no empty category
      branch).
- [ ] **Voice channels stay leaves:** voice channels appear but cannot be
      drilled into or expanded.
- [ ] **`/` tree find:** `/` on the server root → searches channels across the
      whole tree (collapsed nodes included).
- [ ] **Live inside the tree:** post a message from outside into a channel that
      is **drilled open** → the message list updates live (the phase-2
      behaviour is unchanged, no matter where the channel sits in the tree).

## Stoat adapter (phase 3 — write)

Drill into a channel (the flat message list). Four actions: `a` send, `e` edit,
`d` delete, `+` react. The endpoints were verified beforehand with `curl`
against the real instance (against `SavedMessages`).

- [ ] **Send (`a`):** `a` in the message list → an empty `$EDITOR` (markdown).
      Type text, save and close → status "Message sent"; the new message
      appears at the bottom of the list (via reload **and** live event). An
      empty buffer → nothing is sent, no error message.
- [ ] **Cancel sending:** `a`, close the editor **without** a change → nothing
      is sent.
- [ ] **Markdown is preserved:** send a message that starts with `#` (e.g.
      `# Heading`) → it is sent **verbatim** (no header is swallowed).
- [ ] **Edit (`e`):** select one of your own messages, `e` → the editor shows
      the **raw body** (no `#` header). Change the body, save → status "Message
      edited"; the row shows the new text plus an "Edited" flag. Saving
      unchanged → "No changes", no round trip.
- [ ] **Edit someone else's:** `e` on another user's message, change the body,
      save → a clean server error (403), no crash.
- [ ] **Delete (`d`):** `d` on one of your own messages → confirmation, then it
      is gone; the list updates.
- [ ] **React (`+`):** `+` on a message → an emoji picker (👍 ❤️ 😂 …), pick
      one → status "Reacted 👍"; the reaction shows up in a second client, or
      in the web UI after a reload.
- [ ] **Live echo:** sending, editing and deleting also fire the live event →
      the list is up to date in a second open pane as well.

## Stoat adapter (phase 4 — structural live events)

Structural changes arrive live, without a reconnect. Trigger them in the
**official Stoat/Revolt client** (or, since the create feature, directly in the
TUI, see the next section) in a server you administer — and keep the TUI next
to it with the Stoat tab open, showing the server tree (or a channel). The wire
shapes were verified beforehand with a WS capture against the real 0.13.7
instance.

- [ ] **Create a channel:** create a text channel in the web client → it
      appears in the TUI tree under the server (uncategorised) **without** `r`.
- [ ] **Rename a channel:** rename the channel in the web client → the new name
      appears live in the tree.
- [ ] **Delete a channel:** delete the channel in the web client → it
      disappears from the tree live (and from its category, if it had one).
- [ ] **Create a category:** create a category in the web client → it appears
      live as its own branch under the server.
- [ ] **Rename a category:** → the new title appears live in the tree.
- [ ] **Move a channel into a category:** assign a channel to a category → it
      moves live out of "uncategorised" into the category branch.
- [ ] **Delete a category:** → the branch disappears live; the channels it held
      slide back into "uncategorised" (or wherever the server reassigns them).
- [ ] **Rename the server:** → the server label updates live.
- [ ] **Cursor behaviour:** a structural change resets the pane cursor (a known
      reload limitation, not a bug) — the tree stays consistent.
- [ ] **Joining and leaving a server (negative check):** it appears or
      disappears **only after a reconnect** — deliberately not live (the
      phase-4 scope boundary).

## Stoat adapter — create a channel or category (`al` / `ay`)

Creating directly from the TUI. Prerequisite: a server you administer, plus the
`al`/`ay` actions in `stoat.yaml` (the server view and the `categories`
ChildDef). `al` and `ay` are **multi-character chords** — they do not live in
`keybindings.content` but are recognised generically through the view keymap
(`ContentView::yaml_action_chord_prefix`); the `a` is stashed as the chord
prefix and the second character triggers.

- [ ] **A channel under the server:** put the cursor on the **server row**,
      type `al` → a name form (one field) opens. Enter a name, confirm → the
      channel appears live under "uncategorised" (no `r` needed; the gateway
      echoes `ChannelCreate`).
- [ ] **A category under the server:** cursor on the **server row**, type `ay`
      → form → name → the category appears live as its own branch
      (`ServerUpdate` with the full category list).
- [ ] **A channel under a category:** cursor on a **category row**, type `al` →
      form → name → the channel appears live **inside the category branch**.
      (Two steps internally: create the channel plus a server PATCH — one step
      for the user.)
- [ ] **Empty name:** confirm the form with an empty or whitespace-only name →
      a clear error message, no nameless channel or category is created.
- [ ] **`ay` on a category row:** not bound (categories only exist under the
      server) → the `a` is stashed as a prefix, but `ay` triggers nothing and
      falls through cleanly (no hang, no error).
- [ ] **Cancel the chord:** type `a`, then `esc` or a non-matching key → no
      effect, normal operation continues.

## Stoat adapter — rename a channel or category (`R`)

Renaming from the TUI. Prerequisite: a server you administer, plus the `R`
action in `stoat.yaml` (both `channels` ChildDefs and the `categories`
ChildDef). `R` is a **single character** (not a chord) and opens — like `al`
and `ay` — a name form with one field; it is not pre-filled.

- [ ] **A channel under the server:** cursor on an **uncategorised channel
      row**, type `R` → form → new name → the channel row updates live (no `r`
      needed; the gateway echoes `ChannelUpdate`).
- [ ] **A channel under a category:** cursor on a channel row **inside the
      category branch**, `R` → form → new name → the row updates live (the same
      action, `PATCH /channels/{id}`).
- [ ] **A category:** cursor on a **category row**, `R` → form → new name → the
      category header updates live (`ServerUpdate` with the full category list;
      only the title of the target category changes, the channel assignments
      stay).
- [ ] **Empty name:** confirm the form with an empty or whitespace-only name →
      a clear error message, no rename happens.
- [ ] **A server you do not administer:** `R` on a channel or category without
      the permissions → the server rejects it with a clean error message, the
      tree stays unchanged.

## Stoat adapter — channel cut and paste (`a m` / `a p`)

Moving channels between categories. `a m` (cut) **marks** the channel under the
cursor — **nothing is deleted**; only `a p` (paste) reattaches it. It reuses the
generic `mark-move`/`paste-move` actions (the same keys as in Tasks), via
`invoke_action` and `ActionContext.marked`. Prerequisite: a server you
administer. Internally the move is a full-list PATCH of the server categories
(`update_server_categories`), applied live via `ServerUpdate`.

- [ ] **A channel into a category:** cursor on a channel row, `C` (status:
      "Marked … for move") → cursor on a **category row**, `P` → the channel
      moves live into that category and disappears from its old place.
- [ ] **A channel into uncategorised:** `C` on the channel, then cursor on the
      **server row**, `P` → the channel lands in the uncategorised branch.
- [ ] **Paste next to a channel:** `C` on channel A, then cursor on channel B
      (in another category), `P` → A lands in B's category (or in
      uncategorised, if B is uncategorised).
- [ ] **Cancel with a second `C`:** `C` on a channel, then `C` again on the
      same row → "Cut cancelled", no move on a later `P`.
- [ ] **Cancel by switching tabs:** `C` on a channel, switch tabs (e.g. `1`) →
      "Cut cancelled"; back on Stoat, `P` on a category → nothing happens (no
      dangling cut).
- [ ] **`C` never deletes:** after `C` the channel is still visible and
      unchanged; only `P` alters the tree.
- [ ] **`cut` in the top bar plus highlight:** the `C cut` hint sits in the
      **top action bar** (not in the status bar). After `C` it is highlighted
      in the accent colour (bold and underlined) for as long as a cut is armed;
      after `P` or a cancellation (a second `C`, or a tab switch) the highlight
      goes away again.
- [ ] **A different server:** `C` on a channel of server A, then `P` on a
      category or server B → a clean error message ("different server"), no
      move (categories are server-local).

## Stoat adapter — chat layout (`row_layout`)

The message list renders as a chat via `row_layout`: a meta line, the body and
a spacer. Drill into a channel (the split opens the list on the right).

- [ ] **Three lines per message:** every message occupies 3 terminal lines —
      line 1 `author  time`, line 2 the message text, line 3 empty.
- [ ] **Emphasis:** the author in the accent colour, the time dimmed (from
      `style: accent` and `style: text_dim`, overridable via `tui.yaml`).
- [ ] **No column header:** in the chat layout the `Author | Time | Message`
      header row is **not** shown.
- [ ] **Selection:** navigate with `j`/`k` → the selection background covers
      the meta line and the body line, but **not** the blank line between
      messages.
- [ ] **Scrolling:** a list with more messages than screen height → `j` to the
      end scrolls cleanly block by block; the selected message stays fully
      visible (not cut in half).
- [ ] **Actions unchanged:** `e`, `d`, `+`, `p` and `n` still act on the
      selected message (the whole block selection, not individual lines).
- [ ] **Other tabs untouched:** the Jira, Taiga and Postgres tabs still render
      as ordinary single-line tables (no `row_layout` → the old behaviour).

## Stoat adapter — markdown body (`markdown: true`)

The messages' content column is `source: content` plus `markdown: true`, so the
body renders multi-line and soft-wrapped (`ratatui-markdown`). Drill into a
channel.

- [ ] **All lines visible:** a message with several hard line breaks shows
      **every** line, not collapsed into one.
- [ ] **Soft wrap:** a long paragraph wraps at the pane edge; make the pane
      narrower → the same paragraph reflows across more lines (the row height
      grows with it).
- [ ] **Inline styling:** `**bold**`, `*italic*` and `` `code` `` appear
      emphasised; a `# heading` and `- lists` render as such.
- [ ] **Colours from the theme:** body text, headings and emphasis draw their
      colours from `tui.yaml` (the theme bridge) — nothing hard-coded;
      switching the theme changes them.
- [ ] **Selection = background only:** selecting the message lays the selection
      background over the meta line and all body lines **without** flattening
      the foreground colours (author = accent, body styling).
- [ ] **Empty body:** a message without text (e.g. an attachment only) does not
      break the layout — the body line stays empty, the spacer is intact.
- [ ] **Scrolling with tall rows:** very long messages (many body lines) scroll
      cleanly; the selected message stays fully visible.
- [ ] **Other tabs untouched:** columns without `markdown:`
      (Jira/Taiga/Postgres) keep rendering on a single line.

> Known cut-offs: the `/` search does **not** highlight matches inside the
> rendered body; code blocks have no background; syntax highlighting is
> optional and separate.

## Stoat adapter — smooth scroll (`smooth_scroll: true`)

Both `messages` levels have `smooth_scroll: true`. Drill into a channel with
many (ideally multi-line) messages.

- [ ] **Line by line instead of jumping:** ↓ scrolls the content up by **one
      physical line** — a tall message at the top is cut off gradually rather
      than pushed away as a whole block.
- [ ] **No snapping:** the highlight glides along with the content (it may be
      cut off at the edge) and does **not** jump to the top edge on every step.
- [ ] **Hand-over as soon as the next message is visible:** if the next message
      is already on screen, `j` moves the highlight on by **exactly one**
      message (not to the bottom edge). Scrolling up behaves the same way
      upwards.
- [ ] **A long message:** for a message taller than the remaining space, the
      highlight stays put and `j` only scrolls — until the first line of the
      next message appears at the bottom.
- [ ] **No invisible cursor:** when scrolling up, the highlight does not move
      to the previous message while only that message's blank line is visible —
      the cursor is visible at every step.
- [ ] **Actions hit the highlighted message:** `e`, `d`, `+` and `p` operate on
      exactly the currently highlighted message (even when it is cut off at the
      edge).
- [ ] **Half and full page plus g/G:** `Ctrl+d`/`Ctrl+u` scroll by half a pane
      height (in lines); `G`/`g` jump to the end/beginning and explicitly
      select the last/first message.
- [ ] **Bottom clamp:** at the end it is impossible to scroll past the last
      line; the last message stays flush with the bottom.
- [ ] **Reload and live events:** when a new message arrives or `r` is pressed,
      the scroll position stays sensible (no jump to the beginning).
- [ ] **Other tabs untouched:** tabs without `smooth_scroll` (Jira, Taiga,
      Tasks) still scroll discretely, entry by entry.

## Stoat adapter — @-mentions (`@username` plus slug round trip)

Revolt encodes mentions in the body as `<@USERID>`. Display and editing resolve
that the same way as Jira and Taiga do, via
`not_yet_done_content::slug::SlugTable`: display → `@username`, editor →
`@uu-slug` plus a CACHE section, and back to `<@ID>` on save. The completion
list is **server-scoped** (a GET on `/api/servers/{id}/members`, cached once
per server). Prerequisite: open a server channel that holds messages with
mentions.

- [ ] **Displayed as `@username`:** a message mentioning someone shows
      **`@username`** in the list, not the raw `<@01ABC…>` code (in the label
      row **and** in the markdown body).
- [ ] **An unknown ID stays raw:** a mention of a user who is **not** in the
      server (no cache entry) → `<@ID>` stays there verbatim, no crash.
- [ ] **Editing shows slugs plus CACHE:** `e` on one of your own messages with
      a mention → the editor shows `@uu-<name>` instead of `<@ID>`, and at the
      bottom the CACHE section `#### CACHE / available @mentions … ####` with
      all `@uu-…` of the server.
- [ ] **Slug round trip (no-op):** change **nothing** in the editor and save →
      "No changes" (the `@uu-…` are translated back to `<@ID>` correctly, the
      body stays identical — no accidental edit).
- [ ] **Insert a new mention:** copy an `@uu-<name>` from the CACHE section
      into the text in the editor and save → the mentioned user really is
      notified in the web client; afterwards the TUI row shows `@<name>`.
- [ ] **An unknown slug is an error:** type `@uu-nonsense` (not in the CACHE)
      in the editor and save → a clean error "unknown mention slug
      @uu-nonsense", nothing is sent, no crash.
- [ ] **Sending (`a`) with a mention:** `a` in the channel list → an empty
      buffer plus the CACHE section; insert `@uu-<name>`, send the text → the
      mention arrives in the web client, the TUI shows `@<name>`.
- [ ] **Server scoping:** in two different servers the CACHE section holds
      **different** member lists (only the members of the respective server).
- [ ] **DM and group:** in a direct or group channel (no server) the completion
      list is fed from the recipients (the `Ready` snapshot), not from the
      members endpoint.

> Known cut-offs: the member list is cached once per server per session (no
> live refresh when someone joins or leaves); the slug source is the user name
> (the server nickname is not taken into account yet).

## Stoat adapter — type icons in the tree (`icon:`) plus the empty channel

Two things that showed up together: uncategorised channels and categories share
the server level and looked identical; and a channel whose last message had
been deleted kept its expand arrow and unread marker (Stoat does not clean up
`last_message_id`). `icon:` is set per level in `stoat.yaml` (💬 channel, 📁
category), which is why the unread marker was switched to `🔔`.

- [ ] **Expand a server:** uncategorised channels carry `💬`, categories `📁` —
      distinguishable at a glance, with the same indentation as before.
- [ ] **A channel in a category:** carries the same `💬` as in the
      uncategorised branch.
- [ ] **Unread:** a channel with new messages shows `🔔 💬 name` (the marker
      first, then the type icon), both in the unread colour; after reading,
      only `💬 name` remains.
- [ ] **Fuzzy search:** `/` plus a substring → the match highlight still sits
      exactly on the matched part of the **label** (not shifted by the glyph
      width).
- [ ] **An empty channel heals itself:** open a channel whose last message was
      deleted → the list is empty, and afterwards the expand arrow and the
      unread marker disappear from the tree **without** `r` (the message query
      corrects `last_message_id`).
- [ ] **Counter-check:** a channel with real messages keeps its arrow and list;
      a new message brings the arrow and marker straight back.

## Stoat adapter — unread marker in the tab bar

The unread state used to end at the edge of the view: a Stoat tab in the
background looked like any other. Now the tab label itself carries the marker
(`tab.unread_marker`, defaulting to the view's `unread_marker`) and is
highlighted (`tab.unread_style`, bold by default). Only what a pane **currently**
holds is counted.

- [ ] **The marker appears:** stand in another tab while a new message arrives
      in the Stoat tree → the tab turns into `🔔 💬 9 Stoat`, in bold, without a
      keystroke.
- [ ] **The marker disappears:** open the channel and scroll to the newest
      message (ack) → marker and bold type go away at the same moment, the
      label is `💬 9 Stoat` again.
- [ ] **Other tabs untouched:** Jira, Tasks and the rest never show a marker
      (their rows carry no `unread` field).
- [ ] **Width:** when the marker appears, the bar shifts by the emoji width
      without character garbage; on a narrow terminal it may wrap onto a second
      line.
- [ ] **Configuration:** set `tab.unread_style: [italic]` in `stoat.yaml` → the
      label is italic instead of bold; `tab.unread_marker: ""` → only the
      highlight, no glyph.

## Stoat adapter — cursor on the first unread message (`cursor_on_open`)

When a channel was opened, the cursor sat on the **oldest** loaded message —
you had to scroll down to the point where you had stopped reading.
`cursor_on_open: first_unread` on the `messages` level puts it on the first
unread message instead, anchored at the top edge so that the unread ones are
below it.

- [ ] **The jump:** open a channel with several unread messages → the cursor
      sits on the **oldest unread** one, at the top of the pane; the unread
      messages are below it, the history you already read is scrolled away.
- [ ] **Everything read:** open a channel with nothing unread → the cursor sits
      on the **newest** message (at the bottom), not at the top.
- [ ] **Empty channel:** open a channel without messages → no jump, no panic;
      once the first message arrives, the cursor lands on it.
- [ ] **A reload does not move it:** scroll up in the channel, then press `r`
      or have a message sent from outside → the cursor stays where it was (the
      jump belongs to opening, not to loading).
- [ ] **Interplay with the ack:** scroll from the jump target through to the
      last message → `mark_read_on_reach_end` fires as usual, the markers in
      the tree and the tab bar go away.
- [ ] **The ack does not jump away:** select a message you have read (the ack
      triggers a reload) → the cursor stays on the **same** message, even if a
      new one has arrived meanwhile and all rows have shifted up by one
      position.
- [ ] **A deleted row:** delete the selected message from outside, then reload
      → no panic, the cursor stays in the same spot in the pane.
- [ ] **The second branch:** check both for a channel **inside a category** as
      well (the `messages` level is configured twice in `stoat.yaml`).

## Stoat adapter — upload files (`A` / `attach`)

`A` on a channel row opens the file picker (multi-select), uploads every file
and posts them as a message with an empty body. Revolt allows 5 files per
message, so larger selections are spread across several messages. A few small
throwaway files from `/tmp` are enough for the tests.

- [ ] **One file:** `A` on a channel → picker → pick one file → notification
      "Attached 1 file(s) to #channel", the message shows up live in the open
      list.
- [ ] **Multi-select:** 3 files at once → **one** message with all three.
- [ ] **Above the limit:** 6+ files → **several** messages (5 plus the rest),
      no error from the server.
- [ ] **Picker cancelled:** close the picker without a selection → nothing
      happens, no empty message.
- [ ] **Unread stays clean:** after the upload the channel is **not** marked
      unread (the adapter acks its own post).
- [ ] **Add a caption afterwards:** `e` on the posted message → add text →
      `:w` → the text sits above/next to the files, the attachments are
      preserved.
- [ ] **Both branches:** check for a channel **inside a category** as well.
- [ ] **A broken path:** include a file you cannot read in the selection → the
      others are posted anyway, and the message names the one that failed.

## Stoat adapter — attachments as nodes (`stoat:attachment`)

Every uploaded file is also a node below its message. Enter on a message
**with** attachments drills into the file list.

- [ ] **Drill down:** Enter on a message with attachments → a list with file
      name, size and type.
- [ ] **Without attachments:** Enter on an ordinary message → no drill-down, no
      empty list (a message only reports `has_children` when it has files).
- [ ] **`o` opens:** select a file, `o` → the OS viewer opens. All files of the
      message live in the same temp directory, so the viewer can page through
      them.
- [ ] **A second `o` does not re-download:** close the viewer, press `o` again →
      it opens immediately (the bytes are already in the temp directory).
- [ ] **`D` saves everything:** `D` → enter a target directory (`~` allowed,
      and one that does not exist yet) → **all** files of the message end up
      there.
- [ ] **The target directory is a file:** give the path of an existing file → a
      clear error message, no partial download.
- [ ] **No deleting:** there is deliberately no delete action at this level
      (Revolt cannot remove individual files from a message).
- [ ] **Both branches:** check below a channel **inside a category** as well.

## Inline images in the terminal (`images:` in `tui.yaml`)

A markdown column (`markdown: true`) draws `![alt](url)` as a **real image**
between the text lines when the terminal can do graphics (Kitty, iTerm2, Sixel
— detected automatically at startup). In the Stoat chat the images come from
the image attachments that the adapter renders into the body as markdown
images. Test in a channel with at least one screenshot attachment.

- [ ] **The image appears:** open the channel → the image is drawn at the spot
      where the attachment sits in the body, not as `[image: …]` text.
- [ ] **Loading afterwards:** right after opening, the placeholder shows
      briefly, then the image appears by itself — without a keystroke and
      without `r`.
- [ ] **Loaded once:** scroll over the message repeatedly, or press `r` → the
      image is **not** downloaded again (no flicker, no new requests in the
      `NYD_DEBUG=1` log).
- [ ] **Scroll clipping:** scroll through the message with `j`/`k` → the image
      is cut off cleanly at the pane edge and grows back in; it does **not**
      paint over the neighbouring rows or past the edge.
- [ ] **Split:** in the coupled chat pane (80 %), check that the image ends at
      the pane boundary and does not bleed into the channel tree on the left.
- [ ] **Height cap:** a tall screenshot (phone format) occupies at most
      `max_height` lines (default 20) — the rest of the conversation stays
      visible. Change the value in `tui.yaml` → it takes effect after a
      restart.
- [ ] **Width:** make the terminal narrower → the image scales with the column
      width, the aspect ratio is preserved.
- [ ] **Resize:** resize the terminal while an image is visible → no ghost
      image, no artefacts in the text.
- [ ] **Fallback without graphics:** the same view in a terminal without
      graphics support (e.g. `xterm`) → every line stays text (`[image: …]`),
      nothing else changes.
- [ ] **Switched off:** `images: { enabled: false }` in `tui.yaml` → as above,
      and the terminal is not even probed at startup.
- [ ] **Broken URL / not an image:** an attachment that cannot be loaded or
      decoded → the placeholder text stays, no panic, and it is **not** retried
      in a loop.
- [ ] **Non-image attachments:** a PDF or ZIP in the body appears as a link
      (`📎 name`), not as an image placeholder.
- [ ] **`i` still works:** `i` on the message still opens the images in the OS
      viewer — inline and external do not exclude each other.
- [ ] **Other views untouched:** a Jira issue with a markdown body renders
      unchanged (no reserved blank lines, no offset).

## Taiga adapter — edit-hang fix (timeout plus non-blocking editor)

Two layers against the "the app freezes completely on edit (`e`) on a Taiga
row" problem. Layer 1 = HTTP timeout plus reconnect retry in the adapter;
layer 2 = the editor's `prepare` runs off-thread instead of blocking.

**Layer 1 — timeout and reconnect:**

- [ ] **The default timeout applies:** without `request_timeout_secs` in
      `taiga-adapter.yaml` everything behaves as before; a healthy but slow
      instance still answers (default 20 s).
- [ ] **A dead socket gives an error instead of a freeze:** while the app is
      running, cut the connection to the Taiga instance hard (e.g. block the
      network or the tunnel), then press `e` on a row. Expected: after roughly
      the timeout, one reconnect attempt, then a clean error message ("Failed
      to load …" or a network error) — **never** a permanent hang.
- [ ] **A short timeout for testing:** set `request_timeout_secs: 3` and block
      the tunnel → the error arrives after ~6 s (2 attempts), the app stays
      usable.
- [ ] **`connect_timeout_secs` separately:** without a value it is
      `min(request, 10)`. With an explicit `connect_timeout_secs: 30`, for
      instance, establishing a connection on a slow line may take longer than
      10 s without aborting wrongly (a healthy but slowly connecting instance).
- [ ] **Reconnect heals a transient drop:** cut the connection briefly and
      restore it right away → the second (retry) attempt goes through, no
      user-visible error.

**Layer 2 — non-blocking editor dispatch (all adapters):**

- [ ] **The UI stays responsive:** `e` on a Taiga row over a slow connection →
      the notification "⏳ Opening editor: …" appears immediately and the TUI
      keeps accepting input meanwhile (scrolling, switching tabs), so it does
      not freeze.
- [ ] **The editor opens normally:** over a healthy connection `$EDITOR` opens
      as usual; the "Opening editor…" notification disappears when it opens
      (other notifications stay).
- [ ] **No double open:** press `e` again while "Opening editor…" is running →
      "Editor is already open", no second load.
- [ ] **Error notification:** if the `prepare` fails (dead socket), the status
      line shows the error and **no** empty editor opens.
- [ ] **Other adapters unchanged:** Jira, Postgres, Confluence and Stoat — `e`
      (or their respective editor action) still opens correctly; the inline and
      pause-tui editor profiles work (the `pending_editor_request` path).

> Known cut-offs: there is no explicit "cancel" during loading — the wait is
> bounded by the adapter timeout (layer 1) anyway, and the generation token
> discards a stale session if something is reopened meanwhile. The retry only
> covers transport errors, not HTTP statuses (4xx/5xx); the multipart upload
> (`upload_attachment`) has no retry (the form is not cloneable) but is
> protected by the timeout.

## Postgres — retry after a failed first load (empty tree)

Prerequisite: make the Postgres tab reachable or unreachable so that the first
`list databases` load fails (e.g. the tunnel target is down, or a short
`query_timeout_secs`).

- [ ] Open the Postgres tab, the load fails → banner "Fetch failed: list
      databases: …".
- [ ] **Press `r` → a reload is triggered** (the banner switches to "Retrying
      …"/"Connecting …", not silently nothing). That was the bug: in an empty
      tree there was no cursor row → the view actions (including `reload`) were
      not resolved and `r` fizzled out.
- [ ] Restore the connection, `r` → the databases load, the banner goes away.
- [ ] `f` (fuzzy filter) and `/` (search) are usable in the empty tree as well
      (the same root fallback logic).

## Postgres — `auto_connect: never` (no auto-connect, only `r`)

`adapter.auto_connect: never` in `postgres.yaml` — that is the default, so
the test holds without the line as well.

- [ ] App start: the Postgres tab does **not** load automatically; banner
      "Press `r` to connect".
- [ ] Switching subtabs (databases/tables/scripts) does not trigger an auto
      load either.
- [ ] `r` establishes the connection and the SSH tunnel and loads.

## `auto_connect` — the three load modes

`adapter.auto_connect` says when an instance may connect: `never` (the
default), `on_open` (the first time its tab is opened) or `startup` (while the
app comes up, unvisited). The older boolean `manual_connect: true|false` still
reads as `never`|`startup`.

### `never` — the default, and the startup login `startup` triggers

- [ ] **The default applies**: **remove** both the `auto_connect` and the
      `manual_connect` line from a view file that has an adapter. Start the TUI
      → the tab does not load, banner "Auto-connect disabled — press `r` to
      connect".
- [ ] **Local tabs opt back in**: `views/tasks.yaml`, `trackings.yaml`,
      `projects.yaml` and `sqlite.yaml` carry `auto_connect: startup`; those
      tabs are populated immediately at startup, as before.
- [ ] **An eager tab's login arrives immediately**: set
      `auto_connect: startup` in a view that requires a login (e.g.
      `kimai.yaml`), lock the password store (`gpgconf --kill gpg-agent`) and
      start the TUI. Expected: the credential popup is there **immediately**,
      even though the Tasks tab is active; its title starts with the tab name
      (`Kimai: …`). Enter → the popup closes, Kimai loads in the background;
      Tasks stays the active tab.
- [ ] **Escape**: press `Esc` instead of Enter → the popup goes away, no second
      popup pops up behind it, the TUI is usable normally. The Kimai tab shows
      the error/connect banner when opened; `r` restarts the login.
- [ ] **Two eager logins**: set `auto_connect: startup` on two views that
      require a login. Expected: **one** popup at a time, the second does not
      overwrite it. After the first is answered or cancelled, the second
      arrives at the latest when its tab is opened.
- [ ] **A manual-connect tab stays quiet**: a tab with `auto_connect: never`
      (or without the line) shows **no** popup at app start — only `r` on that
      tab asks.

### `on_open` — connect on the first visit

Set `auto_connect: on_open` on a remote view (e.g. `taiga.yaml`) that is
**not** the tab the TUI starts on.

- [ ] **Nothing at startup**: start the TUI. The tab shows **no** banner about
      connecting, no request goes out (check `f10` / the adapter log), and no
      credential dialog appears over the tab you are on.
- [ ] **The first switch loads it**: switch to the tab. Expected: the load
      starts right away without pressing `r` — the `Connecting/Busy` banner,
      then the table. Never the "Auto-connect disabled — press `r`" banner:
      an `on_open` tab must not tell you to press a key it does not need.
- [ ] **Its login lands on its own tab**: with the password store locked, the
      credential popup appears only when you switch to the tab, and its title
      names that tab.
- [ ] **Going back does not refetch**: switch away and back several times.
      Expected: the cached table each time, **no** new request. (Only
      `auto_reload` or an explicit `r` refetches.)
- [ ] **A failed load retries on the next visit**: break the connection (VPN
      off), switch to the tab → error banner. Switch away, restore the
      connection, switch back → it tries again by itself and loads.
- [ ] **No double load**: switch to the tab and immediately away and back
      while the first fetch is still running. Expected: one load, not two —
      the banner keeps a single elapsed counter.
- [ ] **Subtabs follow along**: once the tab has loaded, switching subtabs
      loads them transparently (one adapter, one connection) — no second
      "press `r` to connect".
- [ ] **The tab the app starts on**: make an `on_open` view the _first_ tab
      (lowest `tab.order`). Start the TUI → it loads at startup, because it is
      open from the first frame.

### Compatibility with the old boolean

- [ ] `manual_connect: true` alone still behaves exactly like
      `auto_connect: never`; `manual_connect: false` alone like
      `auto_connect: startup`.
- [ ] A file carrying **both** `manual_connect: true` and
      `auto_connect: startup` connects at startup — the newer key wins.
- [ ] A typo (`auto_connect: on-open`) fails the view file at load with a
      message naming `never`, `on_open` and `startup` — it does not silently
      fall back to the default.

## Connect progress — what the login is doing, and for how long

The connect banner names the step it is in and counts its seconds
(`StatusReporter`, `docs/content-adapter-spec.md`). Best seen on a view whose
login runs an SSO script: `jira.yaml` with `auth.bindings[].provider.type:
command`.

- [ ] **The counter moves**: start the TUI with the Jira tab visible. The
      banner reads `Connecting… running the cookie script (1/3) (0s/120s)` and
      the first number counts up once a second. The limits are the ones from
      the config (`retries:` and `timeout_secs:` of the provider), not a fixed 30.
- [ ] **The steps change**: after the browser login finishes, the banner walks
      on through `signing in` and `checking the session`, each restarting the
      counter at `0s` — the clock measures the current step.
- [ ] **The load says what it loads**: once connected, the banner reads
      `Loading issues… (Ns)` (not the unnamed `Loading… (Ns)` of the frontend's
      own counter) and disappears when the rows arrive.
- [ ] **The connect banner is gone when the data is there**: with the rows on
      screen, no `Connecting…` line is left standing — neither during the load
      nor after it. (A `Connecting` that is never ended keeps counting and
      reappears under every finished request, because that is what the request
      restored to.)
- [ ] **A drill-down names itself too**: open a ticket (`o`) and switch to its
      comments → `Loading comments… (Ns)`; attachments and links likewise.
- [ ] **A second attempt is visible**: point the provider at a script that
      exits non-zero (`script: false`) with `retries: 3`. The banner counts
      `(1/3)` → `(2/3)` → `(3/3)`, each with its own restarted clock, then the
      login fails with `Connection failed: …`.
- [ ] **A tab nobody is watching**: with `auto_connect: startup` on a
      background tab, switch to that tab mid-login → the banner is there with a
      counter that matches how long the login has really been running.
- [ ] **No banner when nothing is happening**: after a successful load the
      banner is gone and the CPU stays quiet (the periodic redraw is armed only
      while a live banner exists — `App::needs_periodic_tick`).
- [ ] **CLI parity**: `nyd cli adapter jira ls` prints one `nyd: Connecting… …`
      line per step on stderr (not one per second), then the rows on stdout.

## Postgres — an `auth:` block instead of the gpg pinentry

Prerequisite: switch `postgres-adapter.yaml` to the delegating form (see
`docs/examples/views/postgres-adapter.yaml`, section "One credential script for
the whole connection"): `auth.mechanism: password` with `script:`, the bindings
`password` and `ssh_password`, and both slots (`postgres.password` and
`transport.ssh[0].auth.password`) set to `{ type: script-result }`. Run once
with the gpg agent unlocked **and** a second time with it locked
(`gpgconf --kill gpg-agent`).

- [ ] Unlocked store: open the tab → the connection comes up without any
      prompt; **no** gpg pinentry window.
- [ ] Locked store: open the tab → **our** credential popup in the middle of
      the TUI (the header comes from the script, the passphrase is masked).
      Enter → the tunnel and the DB connection come out of **one** script run,
      so exactly **one** dialog for both secrets.
- [ ] Escape in the popup → the load aborts with a message, no repeated
      dialogs; `r` asks again.
- [ ] A wrong passphrase → the script shows its form again with its own error
      message, not a fresh empty dialog.
- [ ] Set `query_timeout_secs` low (e.g. 5) and wait longer in the popup → the
      timeout does **not** run while you are typing (the credentials are
      fetched before the clock starts).
- [ ] Configuration errors are rejected while reading, not on connect: remove
      the `ssh_password` binding but keep the hop delegating → the startup
      error names `transport.ssh[0].auth.password`; set the second hop to
      `script-result` as well → the error names `ssh[1]`.

## Tab order + auto-numbering

The `tabs.order` list in `tui.yaml` (tab names in display order).

- [ ] The tab bar shows the tabs in list order, with the digits
      `1`,`2`,`3`,… as key hints.
- [ ] Digits switch tabs (including `9` for a 9th tab such as Stoat, which
      previously had no key). `0` = 10th tab; from the 11th on, no digit.
- [ ] A view not named in `order` is hidden (but not unloaded) — it comes
      back as soon as its name is added again.
- [ ] `Tab` / `Shift+Tab` cycle through the visible tabs only.
- [ ] An unassigned digit (more digits than tabs) does nothing.
- [ ] `Ctrl+X` does nothing any more (the tab-group switch was removed).
- [ ] Clearing or removing `tabs.order` → all tabs in their natural slot
      order, auto-numbered the same way.
- [ ] Two tabs with the same `tab.name` → **a hard error message** as a
      startup modal; the app shows all tabs and stays usable.
- [ ] Editing `:config` / `tui.yaml` plus a reload → the order is resolved
      again (the active tab snaps to the first visible one if it dropped
      out).

## TaskAdapter (adapterized tasks tab) — A1b + A1c-1 + A1c-2

Prerequisite: copy `docs/examples/views/tasks.yaml` to
`~/.config/not_yet_done/views/tasks.yaml`. The adapter tab runs **alongside**
the native tasks tab (for comparison), this is not the C1 cutover.

- [ ] The tab loads: the forest as a tree, top-level tasks visible, drilling
      into subtasks to any depth; `priority` right-aligned, `created`
      localized.
- [ ] `a` (add) at the root → a markdown buffer with `## Description:` and
      `## Notes:`; enter a description, `:wq` → the new top-level task shows
      up with the cursor on it.
- [ ] `a` with a `parent:` field pointing at an existing task UUID → the task
      ends up as a subtask under that parent.
- [ ] Drilled into a task, `a` → the new task hangs below it as a subtask
      (the buffer has `parent:` prefilled).
- [ ] `e` (edit) on a task → the buffer shows the current fields plus notes;
      change the description, `:wq` → the row updates. The notes file is
      written along with it.
- [ ] `e` → clear the description → `:wq` → reopens with an error banner
      (the description must not be empty).
- [ ] `e` → change `status`/`priority` → applied. An invalid `status` →
      reopens with an inline error.
- [ ] `e` → `tracking: true` → tracking starts (visible in the native
      trackings tab); with the adapter's `allow_parallel: false` other active
      trackings are stopped. `tracking: false` → stops it again.
- [ ] `d` (delete) on a task with subtasks → confirm → the whole subtree is
      gone, with the message "Deleted subtree (N tasks)". Notes are
      soft-deleted.
- [ ] `u` (undelete) → the most recently deleted task(s) come back; with no
      previous deletion → "Nothing to undelete".
- [ ] `a m` (mark-move) on task A, then `a p` (paste-move) on task B → A
      becomes a subtask of B. The "marked …" indicator is visible in between.
- [ ] `a m` on A, `a p` on A itself or on a descendant of A → error (the cycle
      is rejected), nothing changes.
- [ ] A mutation in this tab → the native tasks tab (if open) repaints or
      reloads via a DomainEvent.

### `edit node` (`ctrl+n`) — the subtree-restructuring outline editor

Parity with the old native tasks tab (`ctrl+n` = "edit node"). Prerequisite:
a `tasks.yaml` carrying the `edit node` action (`key: ctrl+n`, `type: edit`,
`id: edit-tree`) on all three levels (tree root, recursive subtask level, flat
`list` view — set that way in the example config). Create a task with several
subtasks and grandchildren.

- [ ] `ctrl+n` on a task → the editor opens with that task **and its entire
      subtree** as an indented checkbox outline (`- [ ] description (p=… id=…)`),
      children indented below their parent task.
- [ ] Re-hang a line (change its indentation) → `:wq` → the task is
      re-parented and its notes move along. In the tree the node sits at its
      new place.
- [ ] Change a line's status marker (`[ ]`→`[x]`) → `:wq` → the status is
      applied. Changing the priority via `(p=N)` → applied as well.
- [ ] Add a new line (indented to fit, without an `id=`) → `:wq` → a new
      subtask is created; nested new lines inherit the right parent.
- [ ] Delete a line (remove it from the buffer) → `:wq` → the task is
      soft-deleted (recoverable via `u`/undelete); whole removed subtrees
      disappear.
- [ ] Several changes in one buffer (re-hang, add, delete, status) → `:wq` →
      all applied in a single pass; the message names the tally.
- [ ] With the adapter's `allow_parallel: false`, mark two lines with the `-t`
      flag → `:wq` → reopens with the error "Only one task can be tracked at a time
      …", the edits are preserved.
- [ ] Save the buffer unchanged → nothing changes (the diff is a no-op).
- [ ] `ctrl+n` is reachable in the flat `list` view (`v`) too, and at every
      drill depth (where it edits the selected task plus its descendants as an
      outline).
- [ ] After applying: the tree is re-snapshotted (DomainEvent → full reload),
      and the native tasks tab (if open) follows suit.

### A1c-1 — the tracking-marker column + the start/stop key

- [ ] The `⏱` column is visible between task and status. Tasks with a running
      tracking show `⏱`, everything else is empty.
- [ ] `t` (toggle-tracking) on an untracked task → `⏱` appears immediately
      (reload); the tracking shows up in the native trackings tab.
- [ ] `t` again on the same task → `⏱` disappears, the tracking is stopped.
- [ ] With the adapter's `allow_parallel: false`: `t` on task B while A is
      running → A's `⏱` disappears and B's appears (exclusive, the default).
- [ ] With `config_inline: '{ allow_parallel: true }'`: `t` on B leaves A's
      `⏱` in place (both run).
- [ ] Tracking started via the `e` buffer (`tracking: true`) → `⏱` appears
      without an extra `t`; `t` toggles consistently afterwards.
- [ ] `t` and the `tracking:` buffer toggle stay in sync (no stale marker):
      after every toggle the column mirrors the live state.

### The tracking marker on a collapsed node (`collapsed_source`)

Prerequisite: a `tasks.yaml` with `collapsed_source: tracking_rollup` on the
`tracking` column (on the root **and** the recursive subtask level — set that
way in the example config). Create a task with (at least) one **subtask** and
start the tracking on the **subtask** (`t`).

- [ ] Parent task **expanded**: `⏱` sits on the running subtask, the parent
      task itself is empty (it shows its own `tracking`, which is empty).
- [ ] **Collapse** the parent task (`h`/←/`zc`): the `⏱` marker now visibly
      bubbles up to the collapsed parent task — the subtree's tracking state
      stays recognizable even though the running task is hidden.
- [ ] **Expand** it again: the parent task goes empty again and `⏱` is back on
      the subtask (the marker does not get stuck).
- [ ] Multi-level: tracking on a grandchild, then collapse two levels above it
      → `⏱` appears on the collapsed grandparent node (the roll-up spans the
      whole ancestor chain).
- [ ] A collapsed parent task **without** any tracking anywhere in its subtree
      stays empty (no bogus `⏱`).
- [ ] Flat list (`v`): the column still shows the node's **own** marker —
      `collapsed_source` is inert here (there is no collapsed state).

### A1c-2 — saved queries + FilterExpr filters (a filtered tree)

Prerequisite: a `tasks.yaml` with the `query:` block (default `open tasks`:
only non-`done`, non-deleted). Create at least one `done` task deep in the
tree and one open sibling task.

- [ ] The tab loads with the default query active: `done` tasks are missing
      from the tree, open tasks are there. An open task **below** a `done`
      parent stays visible — the `done` parent appears as an ancestor, with
      only the matching open child under it.
- [ ] Drilling into a filtered node shows **only** matching children (the
      filter applies at every depth, not just at the root).
- [ ] `q` opens the query menu: the default query `open tasks` is listed.
- [ ] `:query new <name>` with your own `FilterExpr` body (for example
      `[priority, ">=", 5]`) → save → it shows up in the `q` menu; applying it
      filters the tree live.
- [ ] `:query edit <name>` → change the body, `:wq` → the tree re-filters
      immediately (the old subtree cache is discarded, no stale children).
- [ ] `:query delete <name>` → it disappears from the menu; the body file
      under `…/tasks/<id>/<view>/queries/<name>.yaml` is gone.
- [ ] A query with 0 matches → an empty tree, and the reload action (`r`)
      stays reachable (no dead end).
- [ ] Clearing the query or dropping `default` → the whole forest is visible
      again.
- [ ] A structural mutation (add/delete/reparent) → the tree is
      re-snapshotted; the filter is lost until the query is sent again (an
      accepted lifecycle edge, see plan box A1c-2).
- [ ] A saved-query shortcut (Ctrl+f in the `q` menu) bound to a query → the
      key filters the tree directly and survives a YAML reload (the
      `query_shortcut` table).

### A1c (scripts) — `:script` / `x` on the adapterized tasks tab

Prerequisite: a `tasks.yaml` with the `run script` action (key `x`).

- [ ] `x` on a selected task → the script menu opens on the directory
      `<data>/not_yet_done/scripts/tasks/task_item/` (created automatically).
      `:script` from the cmdline opens the same menu.
- [ ] At every drill depth (subtask, sub-subtask) `x` yields the **same**
      directory (the view path is stable, one shared scripts folder).
- [ ] `+name<Enter>` creates a new script from the template and opens the
      editor.
- [ ] Run a script → it receives the task as JSON in the uniform node shape,
      **not** the native `{"task": …}` shape:

  ```json
  {
    "node": {
      "id": "<uuid>",
      "label": "<description>",
      "node_type": "task:item",
      "tab": "tasks",
      "fields": {
        "status": "…",
        "priority": "…",
        "tags": "…",
        "tracking": "…",
        "created": "…",
        "ancestors": "…"
      }
    }
  }
  ```

  `fields.ancestors` is a JSON array string of `[{"id", "description"}, …]`
  from root to parent (excluding the task itself); for a top-level task it is
  `"[]"`.

- [ ] Change the selection (another task, another type mix) → the menu stays
      on the same folder (no shuffling).
- [ ] No task selected / an empty tree → the notification "No row selected",
      no crash.
- [ ] Run the ported `task_to_taiga.py` (under `scripts/tasks/task_item/`) on
      a ticket task (`#<n> - …` under `<slug>/tickets/`) → the Taiga tab
      activates the per-project query and parks the cursor on the item
      `<slug>#<n>` — identical to the behaviour on the native tasks tab.

### Task-1 — `a` (child / top level), `A` (sibling), inheritance

`a` and `A` behave as they do in the native tasks tab:

- [ ] **Tree mode, `a` on a selected task** → an editor buffer with `parent:`
      prefilled to the selected task; `:wq` → the new task hangs **as a
      child** under the selected task (not as a sibling or at top level).
- [ ] **Tree mode, `A` on a selected task** → a buffer with `parent:` set to
      the **parent** of the selected task; `:wq` → the new task is a
      **sibling** (same level). On a top-level task → a new top-level task.
- [ ] **Empty tree (no tasks):** both `a` and `A` → a new **top-level** task
      (the engine resolves the missing selection to the adapter root).
- [ ] **Flat list (`v`):** `a` → a top-level task; `A` → a sibling of the
      selected task (same parent).
- [ ] `a`/`A`, then edit the `parent:` field in the buffer → `:wq` → the
      buffer override wins over the target the key had picked.
- [ ] `U` (Shift+U) on a nested task → the task moves to the topmost level
      (parent_id = None) and appears as a top-level node.
- [ ] `U` on a task that is already top level → the notification "already at
      the top level", nothing changes.

**Action inheritance** (the recursive `subtasks` branch declares no
`actions:` of its own):

- [ ] Drill into a task (the recursive level) → `e`/`a`/`A`/`x`/`ctrl+n`/`r`
      and the node actions `d`/`u`/`s`/`m`/`p`/`U` work there exactly as they do
      on the root level (all inherited via `inherit: true`).
- [ ] `f` (fuzzy filter) and `/` (tree find) are active **only** on the root
      level (not inherited — a validator rule).

## TrackingAdapter (adapterized trackings tab) — A2a + A2b + A2c

Prerequisite: `views/trackings.yaml` (from `docs/examples/views/`) copied to
`~/.config/not_yet_done/views/`. The adapter tab runs next to the bespoke
native trackings tab (until C1).

### A2a — read path + live durations + grouping

- [ ] Open the trackings tab (the adapter one) → a flat list, newest first,
      with the columns marker (`⏱` only while running), path (styled `/a › b`),
      task, started, ended (empty while running) and duration (`H:MM:SS`,
      right-aligned).
- [ ] Start a tracking on the tasks side → the running row shows `⏱`, an empty
      ended, and the duration **ticks adaptively** (fresh: every 5 s; from
      1 min: 10 s; from 10 min: 30 s; from 1 h: 60 s — just like the native
      tab; only that row is patched, no full-reload flicker).
- [ ] Stop the tracking → `⏱` is gone, ended is filled in, the duration is
      static; the ticking stops (no more continuous CPU).
- [ ] `zg` cycles the grouping (day → week → month → year → none) with a
      per-group sum plus a footer grand total.
- [ ] `q` opens the query menu; a saved FilterExpr query (for example
      `description ~ "<word>"`) filters the list; deleting it shows everything
      again.

### A2b — mutations

- [ ] `d` on a row → a confirm dialog; confirm → "Tracking deleted", the row
      disappears (the times are kept in the database).
- [ ] If the deleted row was **active**, the tracking marker of the associated
      task disappears on the tasks tab too (cross-tab via `TrackingChanged`).
- [ ] **Deleted rows dimmed:** adjust the query so deleted trackings fall into
      the visible set (for example `[deleted, =, true]`, or drop the `deleted`
      clause) → the deleted rows appear **dimmed** (the theme's `text_dim`).
      That also applies in the flat list **grouped by day** (the `── day ──`
      headers), not just in the ungrouped or tree view.
- [ ] **`d` on an already deleted (dimmed) row** → **no** confirm dialog, just
      the notification "Already deleted" (no re-delete).
- [ ] `t` on a row → starts or stops tracking on the row's **task**; with the
      adapter's `allow_parallel: false` another running tracking is stopped
      first (the same policy as the tasks tab).
- [ ] `R` on a visible **non-deleted** row → the notification "Restore failed:
      … not deleted" (only deleted rows can be restored — and a query is what
      makes those visible in the first place, see above).
- [ ] **`A` (restore all) is ALWAYS visible in the action bar in the flat list
      view** — right after switching to the tab as well, without drilling
      anywhere (a static `on_container` hint, no `parent:` shortcut any more).
- [ ] **`A` is scoped to the active query** (not the whole database): with the
      default query (which shows only non-deleted ones) `A` finds nothing → the
      notification "No deleted trackings to restore" (no confirm popup, since
      there is nothing to do). Important: a tracking deleted elsewhere that the
      active query does **not** make visible is **not** touched by `A`.
- [ ] Adjust the query so deleted trackings fall into the visible set (for
      example remove the `deleted` clause, or use `[deleted, =, true]`), then
      `A` → a **confirm popup** "Restore N deleted tracking(s)? …" (it names
      the count; where successors exist it adds "Purges M successor intervals —
      irreversible"). `n`/Esc aborts without a change; `y` restores **only the
      ones covered by the query** and reloads the list.
- [ ] `R` on a **deleted (dimmed) row** (one the query makes visible) → a
      **confirm popup** with the same purge warning; `y` runs it, `n` aborts.
- [ ] `x` opens the `:script` menu; a script run against the selected row is
      handed that row's JSON (`{json_file}`).

### Editing start/end (`a e`, action `edit`)

Prerequisite: `views/trackings.yaml` binds `{ key: 'a e', id: edit }` and the
adapter has `group_paths: ["^/Work", "^/Autotrack"]`.

- [ ] `a e` on a completed row → the editor opens with a comment naming the
      task path and `start:` / `end:` lines in local time
      (`YYYY-MM-DD HH:MM:SS`), cursor on `start:`.
- [ ] Change both times (also try short forms like `9:15`), save → "Tracking
      edited"; the row shows the new times, and `R` on the now dimmed original
      (query showing deleted ones) brings back the old interval.
- [ ] Save without a change → nothing is written (the editor reports cancel or
      "Tracking unchanged").
- [ ] Widen a `/Work/…` tracking over another `/Work/…` tracking → refused
      with "Edited tracking would overlap /Work/… (start – end)"; the row stays
      as it was.
- [ ] Widen it over an `/Autotrack/…` tracking only → accepted (another group).
- [ ] End before start, or a time in the future → refused, row unchanged.
- [ ] `a e` on the **running** row → `end:` is empty; a new start is accepted
      (the row keeps running); filling in `end:` refuses the whole edit.
- [ ] CLI: `nyd adapter trackings <id> edit` opens `$EDITOR` with the same
      buffer; `-m $'start: …\nend: …'` applies it without an editor.

### A2c — condensed (adapter-side condensing, `tracking:condensed-row`)

- [ ] `v` switches to the **condensed** subtab; `a` switches back to the flat
      list.
- [ ] Condensed shows a `── 2026-… ──` header per **day** with that day's sum,
      and below it **one row per task** with the path, the task name and that
      task's summed duration **on that day**. A task tracked on two days
      appears twice (once per day).
- [ ] Two **different** tasks with the same name do **not** merge (the inner
      grouping keys on `task_id`, not on the label).
- [ ] `zg` rotates only the **outer** (day) level (day→week→month→year→none);
      the per-task breakdown stays. On `none` → one row per task across the
      whole filtered period.
- [ ] A condensed row is **selectable**; `d`/`t` act on the row's
      representative tracking (a known limitation: the action hits a single
      interval, not the task's whole daily sum).
- [ ] The saved-query filter (`q`) applies in the condensed subtab too.

### A2c — tree (own/cumulated, M4 `tree_aggregate`)

- [ ] `T` (Shift+t) switches to the **tree** subtab; `a` switches back to the
      flat list. Lowercase `t` remains toggle-tracking on the row — the two do
      **not** collide.
- [ ] The tree shows the **task forest** (tasks, not individual intervals);
      only tasks with tracked time **somewhere in their subtree** appear
      (untracked branches are hidden, the path down to tracked leaves stays
      visible).
- [ ] The `Duration` column initially shows the **cumulated** subtree sum
      (default `cumulated`). `zt` switches all `tree_aggregate` columns to the
      task's **own** duration (and back). (`zt` is only active because the
      trackings adapter reports `supports_tree_aggregation` — the capability
      gate. A `tree_aggregate:` in the YAML alone is not enough.)
- [ ] A parent task without a tracking of its own but with tracked children
      shows cumulated > 0 (own value 0:00:00 after `zt`).
- [ ] Drilling in (Enter/→) expands the subtasks; the same `tree_aggregate`
      column applies at every depth.
- [ ] The `⏱` marker appears on tasks with a running tracking; `t` starts or
      stops tracking on the selected task (sharing the exclusivity policy with
      the tasks tab) and the tree reloads.
- [ ] **Limitation:** no live tick in the tree (durations are baked at load
      time, as in condensed); an `r` reload refreshes them.

## Saved-Query-Shortcut-Validierung (Content-Tabs)

Saved-query shortcuts claim tab-wide on the view claim level and would shadow
every key dispatched after them (navigation keys, chords, …). Test both check
paths:

- [ ] **Set time:** open the q menu, press `ctrl+s` on a query (bind a
      shortcut), then press `j` → the modal "Shortcut 'j' is already taken by
      common.list_next!" and a re-prompt; `v` → a conflict with the subtab key;
      `w` → a conflict with a window chord (the leader prefix); `z` → a
      conflict with `content.cycle_grouping` (a chord prefix); `d` → a conflict
      with the YAML node action. `esc` aborts.
- [ ] A free key (for example `M`) is accepted: "Favorite … added".
- [ ] **Load time:** write a colliding row directly into `query_shortcut` (or
      make a config change that lets an existing shortcut collide) → at startup
      the notification "<Tab>: saved-query shortcut [x] ('name') shadows … —
      rebind it via the query menu" appears; the shortcut stays active.

## Column config (`c`) on content tabs

On every non-trackings tab, `c` used to open the **native tasks** column popup
(and applying it would have overwritten that tab's settings). It is now
generic, per level:

- [x] Adapter tab (for example "Trackings"): `c` shows the columns of the
      active view (not the tasks columns); `Space` hides a column (taskpath,
      say) → the table is rebuilt without it immediately.
- [x] Persistence: restart the app → the column stays hidden (the settings row
      `content_columns:<Tab>` as a JSON map).
- [x] Reset: re-enable the column and move it back to its YAML position with
      `Ctrl+D` → the override is removed and the settings row deleted
      (`SELECT key FROM settings WHERE key LIKE 'content_columns%'` comes back
      empty).
- [x] Tree mode ("Tasks"): `c` shows the columns of the cursor's level; the
      `tree_label` column (task) is fixed (`Space` has no effect); toggling
      another column (created) takes effect immediately, and reset works as
      above.
- [x] Native tabs (tasks/trackings): the popup is unchanged (display names,
      toggling, persistence in `tree_columns`/`tracking_columns`).
- [ ] Auto-fallback level (Postgres rows): `c` → the notification "This level
      has no configurable columns" (there is a unit test, untested live — it
      needs a connected Postgres instance).

## The default query + query-menu styling

The query menu (`q`) now shares its popup chrome with the column-config popup
(SearchablePopup renders via `popup_utils`), and `ctrl+t` marks the selected
saved query as the default, which is applied automatically at app startup.

- [x] Looks: the query menu (content and native), the script menu and the tag
      menu all show the unified chrome (rounded border, wrapped hint line, the
      cursor line highlighted instead of a colour bar); saved-query shortcuts
      appear as a `[key]` suffix.
- [x] Content tab ("Trackings"): `ctrl+t` on "2 months" → the notification
      "Default query: 2 months", the settings row `default_query:<scope>` is
      created; restart the app → the query is active (the action bar shows it)
      and the menu shows `★ 2 months`.
- [x] Toggle off: `ctrl+t` on the marked query → "Default query cleared", the
      settings row is deleted.
- [x] Native tasks tab: `ctrl+t` on "All" → a restart applies "All" even
      though "2 months" was active last (the default beats the last-active
      restore); toggling it off restores the old behaviour.
- [x] Postgres script menu: no `default` hint, `ctrl+t` has no effect (scripts
      are not queries; via `open_without_default`).
- [ ] A default query with mandatory variables (`{var}`): it is applied raw at
      startup (without the variable popup) — behaviour documented, untested
      live.

## Configurable tree lines and expansion markers (`tree_lines` / `tree_markers`)

Per tree (the root `ViewDef`) the box lines (`├──`/`└──`/`│`) and the expansion
markers (`▶`/`▼`) are configurable separately: `tree_lines: false` replaces the
lines with indentation (two spaces per depth level), and `tree_markers:`
overrides (`collapsed`/`expanded`) or hides (`enabled: false`) the markers.

- [x] Postgres tab (`tree_lines: false` in the user config): expand a database
      four levels deep → the schema and table levels are merely indented,
      without `├──`/`└──` lines; the `▶`/`▼` markers are still there.
- [x] A tab without any configuration ("Tasks"): lines and markers unchanged
      (the default behaviour).
- [ ] `tree_markers.enabled: false` (set temporarily): the lines stay, the
      markers disappear; expanding with Enter still works (unit-tested, open
      live).
- [x] With `tree_lines: false` the connector colour still colours the marker
      run (in the capture: markers in the `tree_connector` colour).

## Initial expansion depth (`expand_depth`) + list view (`task:flat`)

Tasks-adapter parity with the native tab: `expand_depth: 2` on the root
`ViewDef` expands depths 0 and 1 automatically after loading (a one-shot
cascade over the normal expand path, mirroring
`tasks.tree.default_expand_depth: 2`); the second view `list` (`node_type:
task:flat`, subtab key `v`, back with `t`) shows the whole forest as a flat
table in DFS order.

- [x] Open "Tasks": three levels are visible right away (roots, children and
      grandchildren expanded), deeper levels stay closed.
- [x] Collapse a node manually, then press `r` (reload): the node stays
      collapsed — the cascade is one-shot and expands nothing against the user
      once it has finished.
- [x] Press `v`: a flat list of all tasks (every depth, no markers or
      indentation, DFS order); `t` switches back to the tree with the expansion
      state preserved.
- [x] In the list view: `e` opens the edit session of the selected row just as
      in the tree (`s` toggle-tracking uses the same invoke path; deliberately
      not pressed live — it would start or stop a real tracking).
- [ ] Apply a saved query in the list view (`q`): only the matches themselves
      appear, no ancestor rows (unit-tested, open live).

## The default query on all trackings subtabs (`query.inherit_default`)

The user default (★ in the q menu) is only stamped onto the tab's default view
at startup. `query.inherit_default: true` (condensed and tree in
trackings.yaml) stamps it onto the respective subtab as well; the tree filters
adapter-side there (the projection is re-folded from the visible trackings,
`propagates_query_to_subtree`).

- [x] Start the app with a ★ default: the normal, condensed AND tree subtabs
      all show the default query's name as the active query in the action bar
      (the limitation is unchanged: a default with a `{var}` variable is
      applied raw, i.e. effectively unfiltered — as on the default view).
- [ ] A subtab without `inherit_default` (the tasks list view, say): the
      default query still does NOT apply there (opt-in behaviour; unit-tested,
      open live).
- [x] In the tree subtab, `q` → apply a saved query: the root shows the
      filtered sum; expanding the branches stays filtered (only branches with
      visible time, and identical sums all the way up the chain when a single
      branch matches).
- [x] Back to the flat list after applying (`a`): its own query is unchanged
      (the pane state stays separate; only the startup default is shared).

## The group-by menu (`u`) on content tabs (`content.group_menu`)

Direct-jump parity with the native trackings `u`: a hotkey popup over the five
`zg` states (no grouping/day/week/month/year). Only active when the level
configures a `group_by:`; the choice is view state (not persisted, like `zg` —
the native one persisted via `SaveTrackingGrouping`).

- [x] Trackings, normal subtab: the action bar shows `u group`; `u` opens the
      "Group by" popup in the native look (standard chrome, `●` marks the
      current state (day), the hotkey letter underlined in the label, the
      keybinding legend at the bottom).
- [x] `w` jumps straight to weekly grouping (the header `── W24 2026`) with
      per-week sums; `u` → `n` removes the grouping (a flat list; the aggregate
      column and the Σ footer disappear, as with `zg` on "ungrouped").
- [x] Arrows plus Enter/Space select as well; Esc closes without a change.
- [x] Condensed subtab: `u` → `m` rotates only the day-bucket level to month
      (`── 2026-06`), the adapter-side per-task breakdown stays.
- [x] On a level without a `group_by` (tasks, say): no `u group` hint, `u`
      stays free for YAML actions.

## The trackings tree: always expanded, no markers (`expand_depth: all`)

Native parity for the trackings tree subtab: the legacy tree was always fully
open and had no expansion markers. `expand_depth: all` (a new value; the
cascade runs until nothing expandable is left) plus
`tree_markers.enabled: false` in trackings.yaml.

- [x] Trackings → `t` (tree): the whole tree is fully expanded right away —
      every level visible, without pressing Enter.
- [x] No `▶`/`▼` markers in front of the rows; the box connectors
      (`├──`/`└──`) stay.
- [x] Collapse a branch manually (Enter), then switch subtabs and come back:
      the state holds — the cascade is one-shot and expands nothing against the
      user again.
- [x] Apply a saved query (`q`): the filtered tree is fully expanded right
      away too (a new query re-arms the cascade). That holds with the cursor
      deep in the tree and after manual expanding and collapsing as well (a
      regression: an out-of-range cursor aborted the table rebuild → a stale
      display).

### Deep trees expand completely (the cascade stays armed)

Bugfix: the `expand_depth: all` cascade is pumped once per asynchronously
arriving child level. With several sibling branches loading in parallel, one
branch could run out (hit a leaf) **while** another was still in flight — the
pump for that leaf found nothing left and disarmed the cascade prematurely.
The consequence: only the top one or two levels expanded, deeper branches
stayed closed. Fix: the cascade only disarms once no already-expanded level is
still waiting for its children.

- [ ] Trackings → `t` (tree) with a **multi-level** task tree (≥3 levels,
      several siblings with branches of differing depth): after loading, the
      tree is **completely** open down to the last tracked leaf — not just the
      top two levels. Exactly as much is visible as in the native trackings
      tab.
- [ ] The grouped tree (day buckets) also expands every bucket subtree
      completely, not just the first task level.

### `s` (toggle-tracking) refreshes the view immediately

Bugfix: `s` mostly did **not** refresh the TUI in the trackings tabs (flat /
condensed / tree) right away. The reason: the toggle returned `Noop` and
relied on bridge row patches, or (in the tree) on a `PatchRow` dispatch.
Neither often hit the visible row — a _start_ creates a new, still invisible
interval (no row to patch), and `patch_row` only searches the depth-0 rows, so
deeper tree nodes were not refreshed at all. The `Noop`/`PatchRow` solution
only existed because a full `Reload` used to trigger the O(N²) expand cascade
(slow, and it blocked input).

Fix: with the eager-subtree improvement (`supports_eager_subtree`) a `Reload`
renews the entire expanded tree in **one** `list_subtree` call. The toggle
therefore simply returns `Reload` in all three views (identical to the tasks
logic) — re-folding own/cumulated values, ancestor aggregates and markers
consistently. The `PatchRow` dispatch is gone entirely.

> During the smoke test do **not** toggle a real tracking on real rows —
> create a throwaway task and track on that one.

- [ ] Trackings → tree, deeply and fully expanded: `s` on a **nested** row
      flips that row's `⏱` marker **immediately** (on when starting, off when
      stopping); the tree stays fully expanded, the reload is quick (no
      seconds-long collapse or input freeze), and the selection stays on the
      row. The ancestors' cumulated seconds are correct without an extra `r`.
- [ ] Trackings → flat list (`a`) and condensed (`v`): `s` on a running row
      stops it (`⏱` gone, the duration frozen); `s` on a stopped row starts a
      new interval that becomes visible immediately.
- [ ] Tasks → tree: `t` (toggle-tracking) flips the row's `⏱` marker
      immediately (unchanged — it already used `Reload`).

## The trackings tree: grouping via the adapter (`group_by_via_adapter`)

Native parity, point (3): the legacy tree grouped by day (one group header per
day, with the task tree below it showing only that day's durations). The
generic mechanism: the engine passes the active `group_by` through in the root
`list()`, the adapter returns `tracking:tree-group` bucket nodes with subtrees
folded per bucket; `zg`/`u` mean a reload.

- [ ] Trackings → `t` (tree): day groups as `── label` header rows (not
      selectable, header style, the label as in the grouped flat list:
      `W24 2026-06-08 Mon`), newest day first. The task rows below them start
      at indentation 0 (no extra level under the header). Fully expanded (the
      expand_depth cascade), and quick to build (no seconds-long build — folds
      and query resolution are memoized per snapshot).
- [ ] The subtree under a header: the durations are those of the respective
      day (the same task under two days shows different values). The columns
      are as in the native tab: `⏱`, task, own, cumulated; on top of that a
      **total** column closes each day on its last row (the timesheet layout).
      The cursor skips the header rows.
- [ ] `zg` rotates day → week → month → year → no grouping → day; every step
      reloads. "No grouping" shows the unbucketed task tree without headers and
      without the total column (as before this feature). The `u` menu jumps
      directly, `●` marks the active state.
- [ ] A saved query (`q`) on the grouped tree: buckets and subtrees are
      re-folded from the visible trackings; empty buckets disappear. The
      grouping state survives applying the query.
- [ ] `s` (toggle-tracking) works on a task row inside a bucket; on a bucket
      row `s` is unbound (a read-only aggregate). ⚠ during the smoke test only
      toggle on a throwaway task.

### `s` in the grouped tree refreshes only the now bucket

In the **grouped** tree (by day, for instance) every bucket is a subtree
aggregated on its own. An `s` (start/stop) only moves the totals of the bucket
that **"now"** falls into — with day grouping that is today, and generally the
bucket of the currently running or most recently touched entry. Instead of
re-folding the whole forest, the frontend therefore reloads **only that one
bucket**: the adapter sends the payload-free `Invalidation::NowAnchored`, the
frontend asks `bucket_for_now(spec)` (the most recent tracking → its bucket),
fetches that bucket's header and subtree and splices them in place; all other
buckets (including their expanded/collapsed state) are left untouched. A
_start_ that creates the period's first entry produces a brand-new bucket → the
frontend then falls back to a full pane reload (so the new bucket appears in
its sort position).

> ⚠ during the smoke test only toggle on a throwaway task, never on real rows.

- [ ] Trackings → `t` (tree), grouped by day, several days expanded: `s` on a
      task row in **today's** bucket flips that row's `⏱` marker and updates
      that bucket's daily total **immediately** — the **other** day buckets do
      not flicker, do not collapse, and their totals stay unchanged. The
      selection stays put.
- [ ] An `s` that creates the **first** entry of the current day (with no
      bucket for today visible before): the new day header appears in the
      correct sort position (the full-reload fallback), the remaining buckets
      stay expanded.
- [ ] "No grouping" (the unbucketed tree): `s` reloads the whole (single) tree
      as before — no now-bucket special case, no regression.

### The live tick in the grouped tree counts up only the now bucket

The **static** tree fold bakes all durations against the snapshot's timestamp —
merely reloading the same snapshot therefore does _not_ tick. To make the
durations in the grouped tree count up live, the adapter folds **only the now
bucket** freshly against the current time on every timer tick: the new hook
`live_group_rows(spec, query)` returns the bucket header (with the total summed
up anew) plus the **running chain** (the running task and its ancestors, whose
cumulated durations grow along) as `Invalidation::Row` patches — only rows that
actually move, everything else is left alone. The framework timer now merely
fires a payload-free `LiveTick`; the folding happens in the frontend.

**Background-tab behaviour (deliberate):** a tick from a tab that is _not_
active has **no** effect on the current tab — it is not redrawn. The tick is
only noted as a flag (`pending_live_refresh`) and evaluated **when you switch
back** to its tab, and then **coalesced**: however many ticks piled up while
you were away, switching back runs exactly one fold against the state as of
then.

> ⚠ during the smoke test only toggle on a throwaway task, never on real rows.

- [ ] Trackings → `t` (tree), grouped by day: start an `s` on a throwaway
      task. In **today's** bucket the task row, its ancestors and the daily
      total **count up live, second by second** — the **other** buckets stand
      still, do not flicker and do not collapse. The selection stays.
- [ ] While the entry is running, switch to a **different** tab and stay there
      for a few seconds: the current tab does **not** redraw because of the
      trackings tick. Switch back → the durations jump to the now-correct value
      **in one step** (no catching up on every single missed tick).
- [ ] Idle (no running entry): **no** live patches happen — the tree stays
      quiet, no unnecessary redrawing.

## Live freshness for tasks/trackings: instant markers, external starts, adaptive ticking

Three freshness fixes for the adapter tabs: (1) a root reload now renews all
**expanded** tree levels too (their cached children used to stay put → `⏱` did
not appear on nested tasks right away); (2) the new trait hook `revalidate()` —
on a tab switch the task and tracking adapters diff the running trackings
against the database and reload on drift (external starts and stops via the
CLI or waybar); (3) the live duration ticks adaptively instead of every second
(5 s → 10 s → 30 s → 60 s, native parity).

- [ ] Tasks, tree expanded: `s` on a **nested** task → `⏱` appears on the row
      immediately (no collapsing or reloading needed); `s` again → the marker
      is gone immediately. ⚠ only toggle on a throwaway task.
- [ ] Trackings flat list: a running row first ticks every 5 s, and after a
      minute noticeably less often (10 s jumps); the CPU stays quiet. After a
      stop the ticking ends.
- [ ] Start a tracking externally (via the CLI `task track …` or waybar, say)
      while another tab is active → switch to tasks: `⏱` is there; switch to
      trackings: the new running row is there and ticks. Stop it externally →
      a tab switch shows the stop.
- [ ] `r` on tasks or trackings picks up the same external change manually —
      in the **tree** with expanded levels as well (where the old state used to
      stay put).
- [ ] Trackings tree/condensed after a toggle or reload: durations are
      consistently fresh (under group headers too).

## Eager subtree (`supports_eager_subtree`, `list_subtree`)

With `expand_depth: all` or `expand_depth: N`, in-memory adapters (tasks,
trackings) return the whole expected subtree in **one** `list_subtree` call
instead of the per-node cascade. The result has to look **identical** to the
cascade — the same rows, the same order, the same expansion depth — just
without the level-by-level loading.

- [ ] Tasks tree view (`expand_depth: all`): after loading, the entire forest
      is open right away — no visible level-by-level unfolding. Test a depth of
      ≥ 3 levels (task → subtask → sub-subtask).
- [ ] Selection/collapse: put the cursor on a deep node, `zc`/collapse and
      expand again → the state is correct (the path scheme matches the
      cascade's).
- [ ] Trackings tree view: same again, fully expanded in one go.
- [ ] `:tree-find "Tasks" id:<uuid>` (via `goto_task`, say) still lands on the
      right node — the eagerly loaded tree is fully searchable.
- [ ] An `r` reload on the eager tree renews every level (a freshly started
      tracking shows `⏱` on a nested task, for instance).
- [ ] Counter-check with a remote tree (Postgres or Confluence, where
      `supports_eager_subtree` is false): it still expands **progressively**
      (level by level) and the UI does not freeze — the eager path deliberately
      does not apply there.

## Fuzzy filter — substring highlighting (tasks/trackings)

Parity with the native tasks tab: the matched substring is highlighted (the
theme's `accent`, bold). In tree mode inside the **label** of the `tree_label`
column (the box connector keeps its `tree_connector` colour), in flat mode
inside the searched columns.

- [ ] Tasks tree view: `f` plus part of a task title → in the remaining rows
      exactly the matched substring is coloured and bold; the box connectors
      (`├──`/`└──`/`▶`) keep their own colour.
- [ ] Several tokens (`foo bar`) → both matching runs in the same label are
      highlighted.
- [ ] A row that only matches via another field (a tag, say) shows **no**
      marking in its label (no bogus highlight).
- [ ] Clear the filter (`esc`) → the highlighting disappears, labels are
      normal again.
- [ ] Flat view (`v`): `f` plus text → matches in the searched columns are
      highlighted; columns that are not searched stay unmarked.
- [ ] A very narrow column or a long label: the highlight stays correctly
      clamped (no panic, and it does not paint over the connector).

## Jump mode (`J`) on content tabs (`content.jump_mode`)

Parity with the native tasks tab's jump (`p` there), here on `Shift+J`. The
default binding is `J`; configurable via `keybindings.content.jump_mode`. The
label alphabet comes from `navigation.jump_chars`.

- [ ] Tasks: press `Shift+J` → the jump overlay is active (the action bar
      shows `J jump`). Type a character that occurs in several visible rows →
      every matching row gets a label, non-matches are dimmed.
- [ ] Type a label → the cursor jumps to the corresponding row.
- [ ] A character that occurs in only **one** visible row → an immediate jump
      without the label phase.
- [ ] A character with no match → the overlay closes, the selection does not
      change.
- [ ] `esc` while the overlay is up → abort, the cursor is unchanged.
- [ ] In a split: `Shift+J` acts only on the **focused** pane; after switching
      panes the jump works there too (a freshly created pane).
- [ ] Trackings (list/condensed/tree): `Shift+J` behaves the same way.
- [ ] The native tasks tab is unchanged: `p` still opens the jump there.

## Stoat: unread highlighting (`unread_style` / `unread_marker`)

Channels and categories with unread messages, plus the headers of unread
messages themselves, are highlighted (a marker glyph plus the theme colour
`unread`, both overridable per view). The source is the Revolt read state
(`sync/unreads` plus acks); a live reload happens on every incoming message.

Prerequisite: the Stoat tab open, the gateway `Ready`, in a server with at
least one channel that holds unread messages.

- [ ] A channel with unread messages shows the marker (💬 by default)
      **before** the channel name in the tree, the name in the `unread` colour
      (`#89b4fa` by default, bold).
- [ ] The category containing such a channel is marked as well (an OR over its
      channels).
- [ ] Drill into the message list: unread messages have a highlighted header
      (the author/time line) in the same colour; read messages look normal.
- [ ] The marker width is right: the emoji (2 cells) does not shift the
      indentation or the following columns, and no connector is cut off.
- [ ] Fuzzy filter (`/`) on an unread channel: the matching runs stay in the
      fuzzy-match colour (which wins over the unread colour), the rest of the
      label is in the unread colour.
- [ ] **Send** a message in an unread channel → the channel and category
      markers disappear (ack on send), without a manual `r`.
- [ ] A new message arrives in another channel → that channel and its category
      are marked live (no manual `r`).
- [ ] With `unread_marker: ""` set in the view → no glyph, but the name and
      headers are still in the unread colour.
- [ ] With `unread_style:` set to another theme colour name → the marker and
      the name/headers use that colour.

### Ack when the cursor is on the newest message (`mark_read_on_reach_end`)

The channel marker also disappears when you move the cursor to the bottom-most
(newest) message of the list — without sending anything and without a manual
`r`. It is configured via `mark_read_on_reach_end: mark-read` on the message
level (both branches in `stoat.yaml`: channels inside and outside a category).
If the hook is missing from the view config, **nothing** happens (no ack, the
marker stays forever) — the most common cause when an older `stoat.yaml` is
installed.

The tree marker (channel plus category) is cleared **locally**: `mark_read` is
the single choke point for "read" and sends `Invalidation::All` itself as soon
as the read mark advances. That way the tree repaints immediately, regardless
of whether the server plays our own ack back as a `ChannelAck`.

- [ ] Drill into an unread channel that has **several** unread messages → the
      unread headers are highlighted and the cursor sits at the top or on one
      of the upper rows; the channel and category markers are still visible (no
      auto-ack on opening).
- [ ] Move the cursor with `j`/arrow-down down to the **bottom-most** (newest)
      row → the channel and category markers disappear in the tree (the ack),
      and the list's header highlighting fades after the reload.
- [ ] Press a key at the end of the list again, or move up and back down →
      no repeated ack flicker (idempotent: the row is read now).
- [ ] Drill into an already read channel and move to the end → nothing changes
      (there is nothing to ack).

## The shortcut menu — the keybinding editor (Ctrl+Y)

User documentation: [`keybinding-editor.md`](keybinding-editor.md). Every edit
action triggers an immediate reload; **always** check that comments and
formatting survive in the affected YAML (`git diff`).

- [ ] `Ctrl+Y` opens the menu; `Tab` switches between the context and all
      tabs; typing filters; keyless actions are listed too.
- [ ] `Ctrl+N` on a view action → record, a single key, `Return` → "Bound …";
      the key fires immediately; `views/*.yaml` gains the `key:` and the
      comments survive.
- [ ] `Ctrl+N` with a chord (`Ctrl+K` then `L`) → stored as
      `key: "ctrl+k l"`; `Backspace` discards the last step; `Esc` aborts (no
      change).
- [ ] `Ctrl+N` on a read-only row (a saved query or script) → a hint, no
      recording.
- [ ] A second binding for the same action → the list `key: [alt1, alt2]` (the
      alternative is appended, the old key stays).
- [ ] `Ctrl+D` with a single binding → gone (`[]` for a built-in in
      `tui.yaml`, and the default no longer fires).
- [ ] `Ctrl+D` with several bindings → a picker; choose one, `Return` → the
      remaining list is written; `Esc` aborts.
- [ ] `Ctrl+R` on a built-in → the `tui.yaml` override disappears and the
      default applies again; on a view action → a no-op.
- [ ] Conflict: record a binding that takes an overlapping binding (including
      a global built-in, or the prefix `k` versus `k l`) → a `y/n` prompt.
      `n`/`Esc` → nothing happens. `y` → the other binding loses the key, the
      new one applies; both files are reloaded.
- [ ] A conflict against a read-only shortcut → reported as unresolvable, the
      binding is rejected.
- [ ] Different tabs never collide (the same key in tab A and tab B → no
      prompt).

## The keymap dump (`not-yet-done-tui --keymap`)

User documentation:
[`keybinding-editor.md`](keybinding-editor.md#dumping-the-keymap-to-the-terminal).
The dump is the shortcut menu's **All tabs** scope on stdout, so the two must
agree.

- [ ] `not-yet-done-tui --keymap` prints and exits; the UI never starts, no
      adapter connects, no banner or log line appears in a TUI running next to
      it.
- [ ] The `Global` section comes first and lists one `Switch to <tab>` row per
      configured tab, then one section per tab and per drilldown level.
- [ ] Pick a binding you know: its key, its action name and its config path
      match what `o k` shows in the All-tabs scope for the same row.
- [ ] Inside a section single keys come before chords, chords before
      modifier keys; the columns line up even in scopes whose label carries a
      `›`.
- [ ] Actions with no key appear only in the trailing `Unbound` section, and
      the header count excludes them.
- [ ] `--keymap <pattern>` narrows on key, action, scope and config path
      alike, case-insensitively; a pattern that matches nothing prints the
      header with `0 bindings`.
- [ ] `--help` prints the usage; an unknown option exits non-zero with the
      usage; a bare argument without `--keymap` is rejected the same way.
- [ ] A binding recorded in the menu (`Ctrl+N`) shows up in the next dump; a
      saved-query or script shortcut (DB-stored) deliberately does not.
- [x] A tab that is loaded but missing from `tabs.order` is named on a line
      under the header, and every one of its scope headings carries
      `(not in tabs.order — unreachable)`. Verified against the live config,
      which has one such tab; `--keymap <that tab>` shows the marker too, and
      `Global` lists no `Switch to` row for it.
- [ ] Put every configured tab into `tabs.order`: the extra line under the
      header disappears and no scope heading is marked.

## The notification bar — display limit + the notification centre (`f10`)

`notifications.max_messages` limits how many messages the **bottom** bar shows
at once (`0` = unlimited); `notifications.history_limit` limits the running log
of both bars.

- [ ] `max_messages: 1` in `tui.yaml`: trigger two messages in a row → only
      the **newer** one is at the bottom; the older one has been displaced.
- [ ] The upper alert bar is untouched: several `prominent` messages still sit
      up there all at once.
- [ ] `f10` opens the notification centre: both bars' messages on one page,
      **newest first**, each with an `HH:MM:SS` stamp and a marker — `✖` for a
      message from `notify_error`, `▲` for one of the top bar's, `●` otherwise.
      The heading counts them (`5 messages, 1 error`).
- [ ] `j`/`k` move the cursor (a `▍` bar in front of the row); the entry under
      it is unfolded in place, wrapped over the full width, with its line
      breaks kept. A message that already fitted is **not** repeated below
      itself.
- [ ] `Ctrl+D`/`Ctrl+U` and the page keys move a screen, `g`/`G` to the ends;
      more entries than fit show a scroll bar on the right edge.
- [ ] `y` copies the message under the cursor **without** its timestamp; the
      page confirms it (`✓ message copied (N chars)`) and the notification bar
      stays out of it — nothing about the copy appears in the log.
- [ ] `Y` copies everything listed as a timestamped log, alert lines marked
      with `!`, continuation lines indented — the same text `o` opens.
- [ ] `e` narrows the page to the errors (`3 of 12 — errors only` in the
      heading) and back; the entry under the cursor keeps its place across the
      toggle. With the filter on, `Y` and `o` leave the other messages out too.
- [ ] `e` with no error in the log → "No errors in the log — press e for
      everything."
- [ ] `o` closes the page and opens the same log read-only in the editor;
      saving or closing changes nothing.
- [ ] `Esc`/`q` close the page; every other key is swallowed rather than
      closing it (unlike the `f1` overview).
- [ ] `Z` (dismiss) clears the bars, the log stays: `f10` still shows the
      dismissed messages.
- [ ] With no message at all: `f10` opens the page reading "Nothing has been
      reported yet." — not a notification.
- [ ] A log spanning two days (leave the TUI open overnight, or set the clock)
      shows a dated rule where the day turns.
- [ ] The hint in the bottom right names the actual keys
      (`[Z] dismiss  [f10] open`) and follows a rebind of the two actions.
- [ ] A `:config` reload (saving tui.yaml) loses neither the open messages nor
      the log.
- [ ] Rebind both to a **chord** (`show_notifications: z l`,
      `dismiss_notifications: z c`) and reload: `z l` opens the notification
      centre just like `f10` did, and `o` from there still opens a `pause_tui`
      editor profile. This is the regression — the chord branch used to swallow
      the editor request, so every editor-opening global action was a silent
      no-op on a chord while the same action worked on a single key.

## The builtin editor (`builtin: true`, the `vimrealm` crate)

An editor profile with `builtin: true` edits in a pane of the TUI instead of
launching an `$EDITOR` process. The profile lives in `tui.yaml`, for example:

```yaml
editors:
  compose-builtin:
    builtin: true
    height: "30%"
    line_numbers: false
```

Wired up through an action's `editor:` field (Stoat: `views/stoat.yaml`,
actions `new`/`edit`). Back to the real nvim = `editor: compose-below`.

- [ ] Stoat channel → `n`: the pane appears at the **bottom**, above the
      message bars, and its title names the action; the tab, action and status
      bars stay put.
- [ ] Normal mode works: `i a o`, `hjkl`, `w b e`, `0 ^ $`, `dd`, `cw`, `x`,
      `p`, `u` / `Ctrl+R`, counts (`3w`, `2dd`).
- [ ] `q` on its own no longer quits the **app** while the pane is open; `:q!`
      closes the pane, after which `q` quits normally again.
- [ ] `:w` sends the message (`commit_on_save: true`), the pane stays open and
      the status line shows `written`; a second `:w` without a change does
      nothing.
- [ ] `:wq` sends and closes; the new message appears in the list.
- [ ] `:q` with an unsaved change refuses with `E37`, `:q!` discards it.
- [ ] No second editor: pressing `n` again while the pane is open → "Editor is
      already open".
- [ ] Switch to `editor: compose-below` in `stoat.yaml` plus a `:config`
      reload → the real nvim in the Kitty split again, unchanged from before.
- [ ] A long message: soft wrapping in the pane, `j`/`k` move logically (not
      per screen line), and the scrolling follows the cursor.
- [ ] A small terminal: the pane takes at most two thirds of the height and
      the row list stays visible.

### Phase 3: registers, text objects, visual mode, search, dot-repeat, theming

- [ ] Registers: `"ayy` on line 1, cursor on line 2, `"ap` pastes line 1;
      `"Ayy` appends, `"add` deletes without overwriting the unnamed register
      (afterwards `p` still pastes what was yanked before).
- [ ] Text objects: `ciw` in the middle of a word replaces the whole word,
      `daw` takes the space along, `di"` empties a string, `da(` deletes the
      parentheses together with their content — across lines and with nested
      parentheses too.
- [ ] Visual charwise: `v` plus `w`/`l`/`j` selects visibly (the cursor stays
      recognizable inside the selection), `d` deletes the selection, `y` plus
      `p` pastes it, `c` deletes and lands in insert mode.
- [ ] Visual linewise: `V` selects whole lines (including the cell at the end
      of the line), `j` adds lines, `d` deletes them entirely.
- [ ] Visual: `o` jumps to the other end and extends from there; `v` ends it,
      `V` switches to linewise, `Esc` discards; `viw` selects the word.
- [ ] Search: `/word` plus Enter jumps to the next match, `n`/`N` go forwards
      and backwards, a wrap reports "search hit BOTTOM, continuing at TOP";
      `/nothinghere` reports `E486` without moving the cursor; `n` without a
      previous search → `E35`.
- [ ] Dot-repeat: `ciwfoo<Esc>` then `w` `.` replaces the next word the same
      way; `dw` `.` `.` deletes three words; `2.` repeats twice; `u` and `.`
      themselves are not recorded as the "last change".
- [ ] Cursor: in normal mode a block cursor over the character; after `i` it is
      the **real** terminal cursor (shape and blinking as in the query menu),
      no longer a block; `Esc` goes back to the block. With `A` it sits behind
      the last character.
- [ ] The insert boundary: `i` in "ab", then arrow-right twice → the cursor
      sits behind `b`; a typed character is appended (`abc`), it overwrites
      nothing. Same with `End`. In normal mode `l`/arrow-right/`$`/`End` stay
      on `b`.
- [ ] The cursor in command mode: after `:` the terminal cursor sits **in** the
      command line behind what was typed (moving along as you type), not in the
      text; `Esc` brings it back into the buffer.
- [ ] Theming: an empty or missing `vim:` block in `tui-theme.yaml` looks as it
      did before. Then set for instance
      `vim: {selection_bg: "#504945", gutter: "#928374"}`, do a `:config`
      reload and reopen → only those two roles change. Set `cursor_bg` → the
      cursor gets a fixed colour instead of reverse video (and is still visible
      inside a selection).

## Card mode (`card:` per level, toggle key plus persistence)

Setup: take the `card:` block from
[`examples/views/cards.yaml`](examples/views/cards.yaml) into a real content
level with six columns (`columns: 3`, `weights: [1, 1, 2]`, `key: C`,
`gap: 1`) — documentation: [`generic-view-spec.md`](generic-view-spec.md),
section `card:`.

- [ ] Without a `card:` block, `C` stays an ordinary key on that level
      (nothing happens, or an existing binding still applies) and the status
      bar shows no card hint.
- [ ] With a `card:` block: the level starts as a **table** (the declaration
      alone does not switch it), the status bar shows `C cards`.
- [ ] `C` → every row becomes a framed card with **two** lines of three fields
      each (the number of lines is derived, there is no `rows:` in the config);
      the hint changes to `C table`.
- [ ] The right edge: **all** card lines end on exactly the same column, the
      third (wider) slot included; make the terminal narrower and wider → it
      stays flush.
- [ ] Labels: `labels: inline` shows `Label: value`; switch to `none` → values
      only; to `above` → labels on their own line, the card twice as tall.
- [ ] `gap: 1` → a blank line between two cards, and that blank line gets
      **no** highlight when selecting (the cards read as blocks).
- [ ] Borders and labels in theme colours: change `card_border` /
      `card_label` in `tui.yaml` plus a `:config` reload → the borders
      respectively the labels change, the values do not. Then set
      `border_style:` / `label_style:` in the view → they win over the theme
      slots. `border: plain` → square corners, `border: none` → no border.
- [ ] Cursor and selection: `j`/`k` jump from card to card (not line by line),
      and the whole card gets the selection background. The `/` search still
      marks the matches **inside the value** of the card.
- [ ] Column popup (`c`): hide a card field → the field disappears from the
      card and the grid closes up (no gap, and the right edge does not move).
      Show it again → the field is back.
- [ ] `card_mode` survives a restart: `C` on, quit the TUI, start it again →
      the level opens as cards straight away. `C` off (back to the config
      default), restart → a table. (It is stored per level under
      `card_mode:<tab>`; the entry is deleted again when switching back to the
      default.)
- [ ] `default: true` in the config → the level starts as cards; `C` switches
      to the table and **that** survives a restart as well.
- [ ] Split pane: open a second pane on the same level with `wv` → both show
      the same mode, and `C` in one switches both.
- [ ] Grouping: on a level with `group_by:` → no group headers or sums in card
      mode; back to the table → the grouping is there again.
- [ ] Limitations (an expected no): tree levels and `record_detail:` followers
      do not offer `C`. A `markdown: true` field in `card.fields` → a hard
      config error at startup with a clear message (no silent fallback).
- [ ] Chord key (`key: 'v c'`, configured that way live in the Jira tab): `v`
      alone does nothing and waits, `v c` toggles. `v` plus Esc aborts without
      `c` opening the column popup afterwards. A `c` **without** a preceding
      `v` still opens the column popup normally.
- [ ] Collision check: set `card.key` to a key that is already taken on that
      level by accident (`t` in the Jira tab, say) → an error at startup naming
      `views.tickets.card.key` and the colliding action. Undo it afterwards.
- [ ] The keybinding editor (Ctrl+Y) lists the card key as "Toggle card mode"
      and writes a change to `views[*].card.key` in the view YAML.
- [ ] Leave `fields:` out → the card shows **all** columns of the level in the
      table's order (including the ones easily forgotten in an explicit list);
      the number of lines follows as `columns ÷ columns per line`. Hide a
      column in the popup (`c`) → it drops out here as well. A `markdown: true`
      column is skipped silently (no config error — that only applies to an
      **explicitly** listed markdown column).

## The creator column (Jira + Taiga)

Prerequisite: `creator` is listed as a column in the respective view YAML
(`docs/examples/views/jira.yaml` and `taiga.yaml` show the blocks; in an
existing private config it has to be added — otherwise the adapter delivers
the field and the table simply does not show it).

- [ ] Jira tickets: the column "Creator" is filled in and visibly differs from
      "Assignee" on tickets somebody else raised.
- [ ] The bookmarks subtab (`m`) shows the column as well.
- [ ] Taiga list: the same for all four item types. An item whose creator is
      **not** (or no longer) a project member shows the name from the payload,
      or `user-<id>` — not an empty cell.
- [ ] Sorting with `S` → `creator` is in the column list (Jira sorts
      server-side via JQL, Taiga client-side). Ascending, rows without a
      creator end up at the **bottom**, not at the top.
- [ ] Open a ticket with `e`: below the `---` marker there is a `creator:` line
      in the read-only block. Save and close the file without a change → no
      conflict banner (the round-trip guard ignores unknown read-only keys).
- [ ] After saving a ticket the row's creator column stays filled in (the
      post-edit row patch uses the same key).
- [ ] Anon mode: the creator appears pseudonymized, not in the clear.

## The tags column (Taiga)

Same prerequisite as the creator column: `tags` has to be listed in the
private view YAML, otherwise the adapter delivers the field and the table
simply does not show it.

- [ ] Taiga list: the column "Tags" is filled in on tagged items, comma
      separated when there are several, and **empty** on untagged ones — no
      stray comma, no `[]`, no colour codes (Taiga sends `["name", "#hex"]`
      pairs; only the name belongs in the cell).
- [ ] All four item types show it (task, issue, epic, user story).
- [ ] Sorting with `S` → `tags` is in the list. Ascending, untagged rows end
      up at the **bottom**; the order ignores case (`Zeta` after `alpha`).
      Clicking the column header sorts the same way.
- [ ] Open an item with `e`: the `# tags:` line in the buffer lists the same
      tags as the cell. Add one, save → the cell picks it up on the reload.
- [ ] Anon mode: tag names appear replaced, not in the clear (they can carry
      customer or project terms).

## The fix-versions column (Jira)

The column key is `fix_versions` (plural, like Jira's field); JQL only knows
the singular `fixVersion`, which the adapter substitutes when sorting. Here too
the column has to be present in the private view YAML — in `jira.yaml` in
**both** column lists (tickets and bookmarks) and, if used, in `card.fields`.

- [ ] Ticket list: the column "Fix Versions" is filled in on scheduled tickets
      and empty on the rest (no `-`, no `0`). A ticket with several versions
      shows them comma-separated in one cell.
- [ ] The bookmarks subtab (`m`) shows the column as well.
- [ ] Sorting with `S` → `fix_versions` is in the list; ascending, the
      scheduled tickets come first (in Jira's version order, not
      alphabetically), descending they come last. No JQL error banner — that
      would be the symptom if the plural were sent instead of `fixVersion`.
- [ ] Open a ticket with `e`: a `fix_versions:` line in the read-only block
      below the `---` marker. Save it unchanged → no conflict or change banner.
- [ ] After saving, the row's column stays filled in (the post-edit row patch).
- [ ] Card mode (`v c`): the field appears as "Fix Versions" with a label.
- [ ] Anon mode: version names appear replaced (they can contain product or
      customer terms), not verbatim.

## The story-points column (Jira)

The column key is `story_points`. Unlike every other Jira column it is a
**custom** field, so the adapter first has to find out which one: it reads the
instance's field catalogue (`/rest/api/2/field`) once per session and takes the
field named `Story Points` (Server / Data Center) or `Story point estimate`
(Cloud). The adapter file's `story_points_field` pins the id when that lookup
misses. Sorting uses the discovered `cf[<id>]` clause, not the field name. Same
prerequisite as the columns above: it has to be listed in the private view YAML
— in `jira.yaml` in **both** column lists (tickets and bookmarks) and, if used,
in `card.fields`.

- [ ] Ticket list: the column "Story Points" carries the estimate on estimated
      tickets and is empty on the rest — blank, not `-`. A ticket estimated at
      **zero** does show `0`: only an unset field is blank.
- [ ] A whole estimate renders as `5`, not `5.0`; a half one keeps its digits
      (`2.5`).
- [ ] The bookmarks subtab (`m`) shows the column as well.
- [ ] Sorting with `S` → `story_points` is in the list; descending puts the
      biggest estimate first. No JQL error banner — that would be the symptom
      of an unresolved custom-field id.
- [ ] The bookmarks subtab sorts the same column locally and compares it as a
      **number**: `10` sorts after `9`, not before it. Unestimated rows collect
      at the end ascending (the shared rule for every number column, not one of
      this column's own).
- [ ] Open a ticket with `e`: a `story_points:` line in the read-only block
      below the `---` marker. Save it unchanged → no conflict or change banner.
- [ ] After saving, the row's column stays filled in (the post-edit row patch).
- [ ] Card mode (`v c`): the field appears as "Story Points" with a label.
- [ ] Anon mode: the number stays verbatim — an estimate identifies nobody.
- [ ] Set `story_points_field: customfield_<wrong-id>` in the adapter YAML and
      restart: the column goes blank and the ticket list still loads. Remove it
      again → the values come back.

## The labels column (Jira)

The column key is `labels`; JQL knows the same name, so the sort goes to the
server like every other Jira column. Same prerequisite as above: the column
has to be listed in the private view YAML — in `jira.yaml` in **both** column
lists (tickets and bookmarks) and, if used, in `card.fields`. Unlike the other
read-only columns this one is **editable** — via the ticket buffer, not the
cell — which is what the post-edit item below is about.

- [ ] Ticket list: the column "Labels" is filled in on labelled tickets and
      **empty** on the rest (no `[]`, no stray comma). A ticket with several
      labels shows them comma-separated in one cell.
- [ ] The bookmarks subtab (`m`) shows the column as well.
- [ ] Sorting with `S` → `labels` is in the list; ascending, the unlabelled
      tickets come first, descending they come last. No JQL error banner —
      that would be the symptom of a deployment that refuses
      `ORDER BY labels`; the fix is to drop the mapping in `jql.rs`, which
      leaves the column as display-only. (Confirmed accepted against a live
      Jira Server instance; the fallback is for deployments that differ.)
- [ ] Open a ticket with `e`: the `labels:` line above the `---` marker lists
      the same labels as the cell (as `ll-…` slugs). Add one, save → the row's
      cell shows it **immediately**, without a reload (the post-edit row patch
      carries `labels`).
- [ ] Remove every label and save → the cell goes empty, not stale.
- [ ] Card mode (`v c`): the field appears as "Labels" with a label.
- [ ] Anon mode: label names appear replaced (they are project-authored and
      can carry customer or product terms), not verbatim.

## Comment preview: truncating on characters, not bytes

A regression: the preview in the comment list truncated at 80 **bytes**; if
that boundary fell inside a multi-byte character, the panic took the tokio
worker down with it.

- [ ] Select a ticket with a longer comment in a language with umlauts and
      press `C` → the list opens, no crash, and long previews end in `…`.
- [ ] A comment with a multi-byte character right around the boundary (an
      umlaut, an emoji, CJK) → the preview breaks off right after that
      character, no broken bytes in the cell.
- [ ] A server error with a non-ASCII error page (an expired session, say) →
      the error message and the HTTP log appear normally; the truncated body
      snippet does not crash while the error is being _reported_.

## Free-text search (Taiga `text_search`) — matches and the active marker

Three regressions: (1) the query template did not cover `userstory` and
contained a `ref:` block that Taiga ignores (so the response was the complete
unfiltered list); (2) the search's hint went out as soon as it took effect;
(3) the input was substituted into the template as text, so an input carrying
YAML syntax (`#294` — `#` opens a comment) turned the filter into `null`,
which Taiga again answers with the complete unfiltered list.

- [ ] Open the free-text search (the key of the `text_search` action, `s` in
      the example config) and enter a plain ref number (`112`, say) → exactly
      the items with that ref appear, across all types including user stories;
      **no** flood of non-matching rows.
- [ ] The same number with a leading `#` (`#112`) → an identical result. The
      HTTP log (`NYD_DEBUG=1`) shows `?q=%23112`, not `?q=`.
- [ ] Other YAML metacharacters in the input (a leading `-`, a `:`, a `"`) →
      still a search, never a flood and never a parse error.
- [ ] Enter a word from a subject → a full-text search across tasks, issues,
      epics and user stories.
- [ ] A view query with a valueless filter (`q:` with nothing behind it) →
      the view reports the filter as having no value instead of listing
      everything.
- [ ] While typing: the free-text search's hint is marked, the local `/`
      search's hint is **not**.
- [ ] After Enter (with the result list up): the hint stays marked for as long
      as the result list is displayed.
- [ ] Apply another query (the query menu, the default query, the query
      editor) → the marking goes out.
- [ ] Split the pane while the search is active → the new pane inherits the
      query **and** the marking.

## The SQLite tab — files, tables, scripts

Prerequisite: copy `docs/examples/views/sqlite.yaml` and
`docs/examples/views/sqlite-adapter.yaml` to
`~/.config/not_yet_done/views/` and point the `sources:` globs in the adapter
config at your own `.db` files. The tab needs no login and no server — what can
fail is the globbing and the addressing.

### Files and rows (the `sources:` globs)

- [x] Open the tab → one row per matched file, with its size and path. Four
      patterns over a scratch directory of throwaway databases produced three
      rows with the columns Name, Size and Path, the sizes matching what the
      filesystem reports.
- [x] A `**` pattern picks up files from subdirectories; a pattern without
      matches is not an error, it simply yields nothing. The `**` pattern
      brought up a file two directories down, and the pattern aimed at an
      empty directory matched nothing without a banner or a log line — the
      notification page (`z l`) listed only errors from other adapters.
- [x] Two files with the same name in different folders appear as **two** rows
      (the key carries the path hash) and share neither their tables nor their
      script directory. Both rows are called `data.db`, and each expands to
      its own tables. A script created under each landed in its own directory
      below `db_scripts/`, named `<file stem>-<hash>`: same stem, different
      hash.
- [x] Create a new `.db` file → `r` → it is there, without a restart. A file
      created in an already matched directory while the TUI was running
      appeared after one `r`, in sort position, and the nodes that were
      expanded stayed expanded.
- [x] Drill down to `Rows`, page through (`>`/`<`), `o` opens the
      record-detail pane; a table with a BLOB column renders readably instead
      of breaking. `Enter` on a 240-row table opened `Rows` in the coupled
      split and the footer read `Items 1–100 · Page 1`; `>` went on to
      `101–200` and then `201–240` — the last page counts the rows it got, not
      the window it asked for — and `<` came back. `o d` added the record pane
      as a third column, where the BLOB column reads `<blob, 5 bytes>`; in the
      narrower table column the same cell is truncated to `<blob, 5 b…`, not
      broken.

### Per-table scripts (`q` / `Q`)

Until 2026-09-22 none of this could be measured: the adapter advertised
`edit_sql` (so the status bar offered `Q sql` on every table and view) but no
node dispatched it, and the trait's default `invoke_action` turned the key into
a silent no-op — no editor, no error, no log line. Fixed by the arms on
`TableNode` and `ViewNode`; the boxes below start from there.

- [x] `Q` on a table → the editor with the template `SELECT * FROM "t";`.
      Save it, run it, page through it. The editor opens with the right
      template, saving runs the query, and the result renders **with its own
      columns** — a `SELECT id, name … WHERE price < 50` over a 24-row table
      leaves five rows under `id / name`. Over a 240-row table the footer reads
      `Items 1–100 · Page 1`, `>` goes on to `101–200` and `201–240` (the last
      page counts the rows it got), a further `>` is refused and its hint is
      gone from the status bar, `<` walks back to page 1, and `r` puts the tree
      back with its fold state intact. Two bugs were in the way until
      2026-09-22. The level rendered **empty** under the root's
      `Name / Size / Path`: the rows did arrive (the bar counted them), but a
      pane that is a tree takes its columns from the cursor's _configured_
      level, and a query result belongs to no level — a pane now renders flat
      for as long as a custom query is its content. And `>` dropped the result
      to reload the level: the key path carried its own copy of the reload
      call, while the custom-query branch that re-runs the query lived only in
      the helper the action chain used. Both keys now go through that helper.
- [x] `q` after the first save → the script is in the menu. Measured in both
      subtabs: `Q` on `orders`, `:wq`, then `q` lists the one entry `default`
      (the save writes
      `<data>/not_yet_done/sqlite/sqlite/queries/<db>/<table>/default.sql`).
      Two bugs were in the way until 2026-09-22.

      - In a tree the key was not claimed at all.
        `displays_node_scripts()` asked the flat `active_child` (or, at depth
        0, the root `ViewDef`), and in tree mode both answer `databases`,
        which sets no `node_scripts` — so the `node_scripts: true` that the
        `Table` and `View` children carry was never read. It now maps the
        cursor onto its level via `tree_active_child_def`, the same lookup the
        action chains use. `Q` had survived the gap only because `sqlite.yaml`
        binds it a second time as a forced node action.
      - And in the flow this box describes the menu came up **empty**, because
        the pane is showing the query result by then: the selected row is a
        `qrow:` id and names no node, so the store was asked for a row. The
        run state remembers the node the query was issued against, and
        `target_node_script_node_id()` now returns that node for as long as
        its result is the pane's content. In a tree the level could not answer
        at all there (a tree pane has no tree while a query result is its
        content), so the gate is the tab — does any level declare
        `node_scripts` — not the level.

      **Reading the popup:** the node-script menu reuses the saved-query
      popup, chrome and `✦ Queries` title included. The one visible difference
      is the footer — the script menu opens without default-query semantics,
      so its last line lacks `[ctrl+t] default`. The two are easy to mistake
      for one another; an earlier report of a key collision here was that
      mistake, and there is no collision to have: `sqlite.yaml` carries no
      `query:` block at all, so this tab claims no saved-query menu key.

- [x] `Q` one level deeper (in `Rows`) still addresses the table above, not
      the row. The editor opens with `SELECT * FROM "orders";` while the cursor
      stands on a row of the coupled `Rows` pane.
- [x] A multi-statement script → it runs, but without page information (a
      non-paginatable form). `SELECT 1 AS a; SELECT 2 AS b` leaves one row
      under the single column `b`; the `Items … · Page …` footer and the
      `> next page` hint are both gone.
- [x] An `UPDATE` → fails with the hint about `read_only: false`. The editor
      stays open and writes the failure into the buffer as comment lines above
      the offending statement:

      ```
      error returned from database: (code: 8) attempt to write a readonly database (this adapter runs read_only; set read_only: false in its config to allow writes)
      ```

      With the shipped `read_only: false` the same statement answers
      `1 row affected` and the row really changes on disk.

### The script branch below the database (`DB Scripts`)

The same branch as in the Postgres tab (shared code in `sql-core`), just with
`sqlite:` types — so the point here is mainly to check that it hangs there **at
all** and points at the right file.

- [x] `DB Scripts` sits next to `Tables` and `Views` under every database,
      even when no script exists yet. Two fresh `.db` files, no script
      anywhere: both carry the branch.
- [x] `a a` creates a script, `A` a folder; folders nest to any depth. The
      key is the chord **`a a`**, not `a` — `a` is the action leader on this
      level. Both open a one-field form saved with `ctrl+↵`; a folder created
      on a folder nests (`daily/weekly`), and `a a` on that nested folder
      writes its script there. After either the cursor leaves the branch and
      lands back on the database's first child.
- [x] Filesystem check:
      `<data_local>/not_yet_done/sqlite/<instance_id>/db_scripts/<key>/…` —
      `<key>` is the hashed file key, not the path. Measured: the instance id
      of a single-instance adapter is its own type (`sqlite/sqlite/`), and the
      key is `<file stem>-<8 hex>`. Folders are real directories under it.
- [x] `e` edits in place (a temp file with the `.nyd_tmp_` prefix **inside**
      the script directory), `r` renames (keeping the extension), `M` moves.
      `e` opens the script and `:wq` writes it back to its own file; `r` on
      `report.sql` renamed to a name typed **without** an extension keeps the
      `.sql`; `M` with a target folder moves the file and says so. The temp
      file belongs to the **external** editor path only (`open_editor` writes
      it; `editor_in_place: true` just puts it next to the script instead of
      in `$TMPDIR`), so it takes a profile with `command:` + `inline: true` to
      see — measured there: the editor opens
      `<script dir>/.nyd_tmp_<6 chars><ext>` (same extension as the script,
      and inside the **folder** the script lives in, not the branch root),
      `:wq` writes the text back into the script's own file and the temp file
      is gone afterwards. `M` with the field left empty moves back to the
      branch root, a script as well as a folder: `util/probe.sql` answers
      `Moved DB script 'util/probe.sql' → 'probe.sql'`, and `util/deep` ends
      up next to `util`. Until 2026-09-23 the field was required, so the form
      answered `⚠ This field is required` before the action ever saw the
      empty target its own label promises.
- [x] `d` on a non-empty folder refuses with "not empty". It first asks
      `Delete 'daily'? (y/n)`; `y` then answers
      `Delete failed: not empty (2 entries)` and the folder is still there.
- [x] **`X` runs and paginates via LIMIT/OFFSET** (the config binds `X`, not
      `x` — the row levels take `x` for the view scripts tab-wide; `↵` runs it
      too) — that is the deviation from Postgres: the result pane is set to
      `pagination: mode: server`. No error such as "sqlite has no cursor
      pagination"; `>`/`<` page through. Measured over a 240-row table:
      `X` opens the result as a coupled split to the right, the footer reads
      `Items 1–100 · Page 1`, `>` walks to `Items 101–200 · Page 2` and then
      to `Items 201–240 · Page 3` (the last page is clamped to the rows that
      exist, not to the window asked for), a further `>` stays there, and `<`
      walks back. The result pane keeps the focus, so `w h` is the way back
      into the tree — this level sets `back: null`, `Esc` does nothing.
- [x] A script under file A accesses a table that only exists in file B → an
      error from SQLite (proof that it runs against the right file, not against
      the most recently opened one). With the other file's result still on
      screen from the previous run, a script under `other.db` selecting a
      table that only exists in `shop.db` answers
      `Query error: error returned from database: (code: 1) no such table: …`
      and leaves the old result untouched.

### Table completions in the SQLite script editor

The mechanism is the same as in the Postgres tab (see TC-1 … TC-5), but with
**single-stage** tokens — a file has no schema namespace.

Reading them takes the **external** editor profile (`command:` +
`inline: true` + `pause_tui: true`): the completion line is appended to the
editor's temp file, so the builtin editor never shows one.

- [x] `e` on a `.sql` script → the last line is
      `-- table completions: tt_<table>, …` with **all** tables _and views_ of
      the file, without the `sqlite_` internals. Measured on a file holding
      four tables, one view and an `sqlite_sequence` (from an `AUTOINCREMENT`
      column): the line lists the view alongside the tables, alphabetically,
      and leaves `sqlite_sequence` out. It sits one blank line below the
      script text.
- [x] Use a token: `SELECT * FROM tt_<table>;` → `x` returns rows (it expands
      to `"<table>"`). On this tab the key is `X` (see above); the 240-row
      table comes back paginated as it does for the literal name.
- [x] Save, then `cat` the script under
      `<data_local>/not_yet_done/sqlite/<instance_id>/db_scripts/<key>/…`:
      **no** completion line on disk. Another `e` shows it again, exactly once
      (not stacked).
- [x] `e` on a `.py` script in the same branch → no completion line. A freshly
      created `.py` opens completely empty.
- [x] Two files with a table of the same name: the line under file A lists A's
      tables (proof that the key comes from the node ID). With `parts` in both
      files, the script under the second file still lists only that file's
      two tables — even right after running a script against the first one.
- [x] An unknown token (`tt_doesnotexist`) → the SQLite error names the
      literal token, no silent substitution:
      `no such table: tt_doesnotexist`.

## Editing database views (`E` → `edit_view`, SQLite + Postgres)

Views are a **node type of their own** (`sqlite:view` / `postgres:view`) in a
dedicated `Views` branch next to `Tables`. Reading their rows works like a
table's; on top of that comes `E`: it opens the `CREATE VIEW` statement in the
editor, and saving replaces the view. Prerequisite: the `Views` branches from
`docs/examples/views/{sqlite,postgres}.yaml` in your own config, and for SQLite
`read_only: false` in `sqlite-adapter.yaml`.

The binding deliberately carries `type: edit, id: edit_view` and **not** the
default `type: node` — which is why the first item is not a detail but the
proof that the wiring is right.

### Common to both adapters

- [ ] `Views` sits next to `Tables` (under the database in SQLite, under the
      schema in Postgres), even when the database has no view.
- [ ] Drill down to `Rows` → the view's rows, `>`/`<` page through, `o` opens
      the record-detail pane. `Q`/`q` address the view like a table.
- [ ] `E` on a view → the editor with the complete `CREATE VIEW` statement,
      with a header comment explaining what saving does. The buffer extension
      is `.sql` (syntax highlighting in the editor profile).
- [ ] Save without a change → the message "no changes", the view is **not**
      touched. Changing only the trailing semicolon or whitespace also counts
      as no change; reformatting counts as a change.
- [ ] Change the body (add a `WHERE`, say) → the message "view … replaced",
      after which `Rows` shows the new rows and another `E` the new definition
      (the buffer is re-baselined, no conflict warning).
- [ ] **Rename** the view → rejected in the editor, the text is preserved,
      with the hint "rename it back, or create the other view from a DB
      script".
- [ ] Append a second statement (`; DROP TABLE …`) → rejected, nothing runs.
- [ ] Broken SQL (`SELECT * FROM doesnotexist`) → the error from the server or
      the file appears **at the top of the buffer** as a banner, with your own
      text unchanged below it. Saving again after the correction removes the
      banner (it is not saved along).
- [ ] Change the view from outside in parallel (a second `sqlite3` or `psql`),
      then save → a conflict hint with the foreign definition in the buffer
      instead of a silent overwrite.
- [ ] Delete the view from outside, then save → a comprehensible message, no
      panic.
- [ ] The flat `views` view (`v`) → all views; `E` edits there without drilling
      down and without using the tree view.

### SQLite only

- [ ] `read_only: true` (the default) → `E` opens, saving fails with the hint
      about `read_only: false`. The view is still **there** unchanged — the
      drop happens in the same transaction as the create.
- [ ] A successful save keeps the verbatim form:
      `sqlite3 <file> "SELECT sql FROM sqlite_master WHERE name='<view>'"`
      shows exactly the saved text (SQLite does not reformat it).
- [ ] A view that uses another view: the dependent view stays usable after the
      replacement (SQLite only resolves bodies on access — the
      `SELECT … LIMIT 0` test inside the transaction is the actual check).
- [ ] The `Tables` branch lists **no** views any more (and the `kind` column is
      gone from it, since it would be constant).

### Postgres only

- [ ] Saving runs as `CREATE OR REPLACE VIEW`: a dependent view and a granted
      `GRANT` survive (compare `\dp` before and after). Nothing is dropped.
- [ ] **Change the column list** (rename or remove a column) → Postgres
      refuses and the error lands in the banner; appending a new column at the
      end works. No automatic `DROP … CASCADE`.
- [ ] Remove the schema qualifier from the header
      (`CREATE OR REPLACE VIEW v AS …`) → rejected with a hint about the
      `search_path`; nothing runs.
- [ ] Point the header at a **different** schema → rejected ("different
      schema").
- [ ] **Keep working** after a rejection: a normal query on the same tab still
      runs. (Proof that no cached session is stuck in an aborted state — there
      is deliberately no `BEGIN` block.)
- [ ] Paging through the `Rows` of a view without an `ORDER BY` of its own can
      repeat or skip rows; with an `ORDER BY` in the body it is stable. This is
      the expected behaviour: a view has no `ctid` to sort by.
- [ ] A materialized view (`relkind = 'm'`) does **not** appear in the `Views`
      branch.
- [ ] The table completions in the database script editor list views as well.

## Editing data rows (`e` → `edit_row`, SQLite + Postgres)

`e` on a row opens the configured editor with the row as a YAML mapping — one
`column: value` line per cell. Saving builds **one** `UPDATE` from the columns
that actually changed, and runs nothing else. If the statement fails, the
editor reopens with the error message **and** the generated `UPDATE` as a
banner above your own text.

Prerequisite: the `e` binding on the `Rows` levels from
`docs/examples/views/{sqlite,postgres}.yaml`, and for SQLite `read_only: false`
in `sqlite-adapter.yaml`. As with the view editor it is an `actions:` entry
with `type: edit, id: edit_row`, not the default `type: node`.

The core of the test: the row is addressed by the **key values that were read
when it was opened** — not by the offset in the tree row. The offset is only
_how_ the row was found; a page shifting underneath must not redirect the
write.

### Common to both adapters

- [ ] `e` on a table row → editor with all cells as YAML, extension `.yaml`
      (syntax highlighting from the editor profile). The header comment names
      the table, the offset and **what** the row is addressed by.
- [ ] Save without a change → "no changes", no statement runs.
- [ ] Change one cell → the message names the table and "1 column"; the table
      view shows the new value after `r`. Check from the outside (`sqlite3` /
      `psql`): **only** that column was written.
- [ ] Change two cells → "2 columns", a single `UPDATE`.
- [ ] Set a cell to `null` (YAML `null`, not the string) → the column is
      SQL NULL afterwards. Conversely, `"null"` in quotes writes the text.
- [ ] **Delete** a line from the buffer → that column stays untouched (omitting
      means "do not change", not "set to NULL").
- [ ] Mistype a column name → rejected in the buffer, the real column names are
      in the message, your own text is preserved.
- [ ] Broken YAML → rejected with a line number, text preserved.
- [ ] Write multi-line text (block scalar `|`) and special characters
      (`: `, `#`, leading spaces, emoji) → they arrive unchanged in the
      database and come back unchanged on the next `e`.
- [ ] **Change the key column itself** (e.g. `id`) → the `UPDATE` addresses the
      row by its **old** value, i.e. it renames the row instead of creating a
      second one.
- [ ] Change the row from the outside in parallel, then save → conflict notice
      with your own text unchanged in the buffer; saving **again** deliberately
      overwrites.
- [ ] Delete the row from the outside, then save → comprehensible message
      ("nothing was written"), no panic.
- [ ] The statement fails (unique violation, type error, trigger) → the banner
      contains the error message **and** below it "The statement that failed:"
      with the `UPDATE`. Save after fixing it → the banner is gone and is not
      written along.
- [ ] Put the cursor on a row, then delete a row **above** it from the outside,
      then `e` → the row the editor read is the one being edited (or it is
      cleanly rejected), never a neighbouring one.
- [ ] In the record detail pane (`o`) → `e` edits the same row (the pane is
      that same row transposed).
- [ ] Flat `tables` view → `e` works there in exactly the same way.
- [ ] `Rows` of a **view**: `e` is deliberately **not** bound there. If it is
      bound for a test, the adapter rejects it with a pointer to the underlying
      table — no editor opens.

### SQLite only

- [ ] `read_only: true` (the default) → `e` opens, saving fails with a pointer
      to `read_only: false`; the row stays unchanged.
- [ ] Table **without** a primary key → the header comment says that the
      implicit `rowid` is used for addressing; writing works.
- [ ] Table with a composite primary key → `WHERE` names all columns.
- [ ] **BLOB cell** → in the buffer only as a comment:

  ```
  #   column: <blob, N bytes>
  ```

  Uncomment the line and save → rejected ("cannot be written from here"); the
  bytes stay untouched.

- [ ] Row with `NULL` in a key column of a table without a primary key →
      addressed via `rowid`, works anyway.

### Postgres only

- [ ] Table with a primary key → the header names it; writing works.
- [ ] Table **without** a PK but with a unique index over NOT NULL columns →
      the header names the index **by name**; writing works.
- [ ] Table without a PK and without such an index → `e` rejects with the
      reason (no editor). `ctid` is deliberately **not** used as a substitute,
      because it moves on every `UPDATE`.
- [ ] A unique index over a **nullable** column does not count as a key (two
      NULLs do not collide) → the same rejection.
- [ ] Non-text types (`int`, `numeric`, `timestamptz`, `jsonb`, `bytea`,
      array) → the value arrives as text in the buffer, is written as a text
      literal and converted by the column type; a round trip changes nothing.
      `bytea` shows up as `\x…` and comes back as the same bytes.
- [ ] **Keep working** after a rejection: a normal query on the same tab still
      runs (no session in aborted state).

## Adding data rows (`e n` → `new_row`, SQLite + Postgres)

`e n` opens the same editor as `e`, but with a **template of the relation's
columns** instead of a row's cells — one `column: null` line each. Saving
builds **one** `INSERT` from the lines that are still there; a line you delete
is left to the column's `DEFAULT`. The columns the database fills itself open
**commented out**, so the common case is "save straight away and let the
database do the rest".

Prerequisite: the `new_row` binding from
`docs/examples/views/{sqlite,postgres}.yaml` (`key: n` there, `e n` in the live
config), and for SQLite `read_only: false` in `sqlite-adapter.yaml`. Like
`edit_row` it has to be an `actions:` entry with `type: edit, id: new_row` —
`type: node` cannot open an editor, and `type: create` resolves its parent from
the nav stack, which a tree pane does not fill.

The core of the test: it is bound on the **relation** as well as on its rows.
An empty table has no row to stand on, so without the first binding its first
row could never be written.

### Common to both adapters

- [ ] `e n` on a table **row** → editor with every column as `column: null`,
      extension `.yaml`. The header names the relation and lists the columns,
      marking the ones the database fills.
- [ ] `e n` on the **table** itself (one level up in the tree) → the same
      buffer. Do it on a table with **no rows at all** — this is the only way
      to write its first row.
- [ ] Fill two columns, save → notice "row added to …", the level reloads and
      the new row is visible without a manual `r`.
- [ ] Check from the outside (`sqlite3` / `psql`): exactly one row was
      inserted, and only the columns you left in the buffer were named.
- [ ] Leave a line at `null` → the column is SQL NULL. Conversely `"null"` in
      quotes writes the text.
- [ ] **Delete** a line entirely → the column's `DEFAULT` applies (not NULL, if
      it has one). Leaving the line commented out does the same.
- [ ] Delete **every** line and save → "no changes", nothing is inserted. An
      emptied buffer is a change of mind, not a request for a row of defaults.
- [ ] Mistype a column name → rejected in the buffer with the real column names
      in the message; your own text is preserved.
- [ ] Name the same column twice → rejected by name, text preserved.
- [ ] Broken YAML → rejected with a line number, text preserved.
- [ ] Violate a constraint (NOT NULL, unique, foreign key, a type) → the banner
      carries the database's message **and** below it "The statement that
      failed:" with the `INSERT`. Fix it and save → the banner is gone and is
      not written along.
- [ ] Multi-line text (block scalar `|`) and special characters (`: `, `#`,
      leading spaces, emoji) arrive unchanged and come back unchanged on `e`.
- [ ] Flat `tables` view → `e n` works there in exactly the same way, on both
      the table and its rows.
- [ ] `e n` twice in a row → two rows, not one; the second buffer is a fresh
      template, never the first one's text.

### SQLite only

- [ ] `read_only: true` (the default) → `e n` opens, saving fails with a
      pointer to `read_only: false`; nothing is inserted.
- [ ] Table with an `INTEGER PRIMARY KEY` → that column opens commented out
      ("the database fills it"); saving without it assigns the next rowid.
- [ ] Table with a `DEFAULT` on a column → same, and deleting the line applies
      the default.
- [ ] Table with a **generated** column → it is not offered in the buffer at
      all (`PRAGMA table_info` does not list it, and an `INSERT` may not name
      it).
- [ ] `Rows` of a **view**, or the view itself: `e n` is deliberately **not**
      bound. If it is bound for a test, the adapter rejects it with "SQLite
      cannot insert through one" — no editor opens.

### Postgres only

- [ ] Column with `GENERATED … AS IDENTITY` or a `nextval(…)` default → opens
      commented out; saving without it lets postgres assign the value.
- [ ] Column with `GENERATED ALWAYS AS (…) STORED` → not offered at all.
- [ ] Non-text types (`int`, `numeric`, `timestamptz`, `jsonb`, `bytea`,
      array) → written as text literals and converted by the column type; the
      inserted row reads back unchanged with `e`.
- [ ] A **simple view**: `e n` is bound there (unlike in SQLite) and inserts
      into the relation underneath — postgres auto-updatable views work.
- [ ] A view that is **not** auto-updatable (a join, an aggregate) → postgres'
      own refusal lands in the banner together with the `INSERT`. That message
      is the reason nothing is guessed up front.
- [ ] A table in a schema whose name needs quoting → the statement names
      `"schema"."table"`, and the insert works.
- [ ] **Keep working** after a rejection: a normal query on the same tab still
      runs (no session in aborted state).

## View scripts on the SQL row levels (`x`), DB scripts on `X`

Three different notions of "script" meet on the SQL tabs. Above all, the test
is meant to show that they no longer get in each other's way:

| Kind             | what it is                        | key       |
| ---------------- | --------------------------------- | --------- |
| Node scripts     | SQL, belongs to the table/view    | `Q` / `q` |
| DB scripts       | SQL, belongs to the database file | `X`/Enter |
| **View scripts** | any program, payload as `argv[1]` | `x`       |

`x` now sits on **every** row level (tree `Table`, tree `View`, and in the flat
`tables`/`views` listings). Because all of these levels share the same node
type (`sqlite:row` / `postgres:row`), they share **one** script directory:
`~/.local/share/not_yet_done/scripts/<tab>/<root>/<row-type>/`. The flat
listings need `script_source: databases` for that, otherwise their own node
type would be the root and the same scripts would have to exist three times.

- [ ] `x` on a **database** node (root level) opens the menu for
      `scripts/sqlite/sqlite_database/`. Empty directory → the notice "No
      scripts in …, Type +name then Enter to create one", not a silent
      nothing. The payload is `{"node": {…}}` with `fields.path` pointing at
      the file.
- [ ] Thanks to `inherit: true` the same `x` is also present on the levels
      **below** the database (`Tables`, a table, `Views`, a view, the
      `Scripts` branch) — and on the same directory, not one per level.
      Without `inherit` an `actions:` entry only applies to its own level;
      that was why `x` initially only fired on the topmost row.
- [ ] Put an executable test script into
      `~/.local/share/not_yet_done/scripts/sqlite/sqlite_database/sqlite_row/`
      that writes stdin to `/tmp`. `x` on a table row → the menu shows it,
      selecting it runs it.
- [ ] The payload contains the displayed page plus cursor context: `rows[]`
      (`id`, `label`, `fields`), `query`, `selected_index`, `selected_field` —
      `selected_field` follows the column cursor.
- [ ] The same script shows up without further work under `x` on a **view**
      row and in the flat `tables`/`views` listings (one directory, not
      three).
- [ ] Postgres tab: `x` on a row in the `Views` branch shows the same scripts
      as in the `Table` branch.
- [ ] In the `Scripts` branch: cursor on a DB script → the action bar shows
      `X: execute` (not `x`), `X` runs it, Enter does the same. `x` does
      **nothing** wrong there (no running the script as a side effect).
- [ ] No collision warning when the config is loaded (the `f10` log is empty
      as far as keybindings on the SQL tabs are concerned).

## CLI: connection status and credential prompt

The CLI behaves like the TUI, only without `r`: it connects right away,
reports progress on **stderr** (stdout stays pipeable) and asks for
credentials on the terminal. An empty list afterwards really does mean
"nothing there".

- [ ] `nyd adapter <chat-instance> ls` in a terminal → `nyd: Connecting…` on
      stderr, then the server rows. **Never** an empty list with exit 0 while
      the connection is still coming up.
- [ ] The same thing piped (`… ls | cat`) → the status line ends up on stderr,
      the table unchanged on stdout.
- [ ] Local adapter without a background connection (`nyd adapter tasks ls`) →
      no status line, no noticeable delay.
- [ ] Instance with `provider: { type: prompt }` and a deleted session, in a
      terminal → password prompt (masked, on stderr), then the result.
- [ ] The same instance without a TTY (`… ls < /dev/null | cat`) → an error
      message naming the missing fields and pointing at env/file/command/
      keyring, exit ≠ 0 — not an empty list.
- [ ] Backend unreachable → `Connection failed: …` and exit ≠ 0; if the
      connection hangs, the command aborts after 60 s with a timeout message.
- [ ] `nyd adapter <instance> help` works **without** a connection and without
      a credential prompt.

## CLI: auth mechanisms in the config wizard (`config auth` / `config build`)

Since the descriptor rework, only the adapter knows which mechanisms exist.
The wizard and the listing read the same table as the validation — so whatever
is offered here has to be accepted by the factory as well.

- [ ] `nyd config auth jira` → `cookie` and `basic-auth` with label, docs and
      fields; no connection, no credential prompt.
- [ ] `nyd config auth tasks` → "has no authentication", not an empty menu.
- [ ] `nyd config auth doesnotexist` → error with the list of known types.
- [ ] `nyd config build kimai` in a terminal → after the normal fields, a
      legend plus a menu for `auth.mechanism` (no free text), then a provider
      menu per field with the field name in the prompt
      (`auth.token: choose variant`).
- [ ] The generated YAML has `auth:` where the config type declares it (for
      kimai directly after `url:`), not appended at the end.
- [ ] A field whose label the name heuristic gets wrong (kimai `token` → "API
      password") gets a `label:`; `masked:` is absent where the heuristic is
      right anyway.
- [ ] Mechanism with an optional field → the question "bind the optional field
      …?" with default **no**; if declined, the field does not appear in the
      YAML.
- [ ] Escape/Ctrl-C in the mechanism selection → "aborted — no config
      written.", **nothing** on stdout (not even the fields already answered).
- [ ] Put the generated YAML into a view as `adapter.config` → the adapter
      starts without complaining about the auth section.
- [ ] `nyd config template kimai` → a hint line pointing at
      `nyd config auth kimai` on stderr, stdout stays pure YAML.

## Script-driven credentials (`auth.script` + `script-result`)

A script delivers **several** fields at once and only asks when it has to. One
fresh process per round: `{"request": […], "input": {…}}` on stdin, exactly one
of `result` / `form` / `error` on stdout; `input` accumulates the answers
across rounds. Test script (no server, just the protocol — the first round
asks, the second delivers):

```sh
#!/bin/sh
in=$(cat)
case "$in" in
  *'"pin"'*) printf '{"result":{"username":"demo","token":"t-%s"}}' "$$" ;;
  *) printf '{"form":{"header":"Demo-Login","fields":[{"name":"account","label":"Account"},{"name":"pin","masked":true,"optional":true}]}}' ;;
esac
```

- [ ] An `auth.script: <path>` plus two bindings whose provider type is
      `script-result`, in one view → connecting shows **the script's fields**
      (Account, Pin), not the mechanism's fields.
- [ ] The form `header` appears as the popup title (TUI) or above the
      questions (CLI), not the generic "Login: <tab>".
- [ ] TUI: leave the pin empty (`optional`) → Enter submits; empty account →
      "Required: Account", no submit.
- [ ] Both fields from a single script answer → the script runs **once** per
      round, not once per binding (visible from the `$$` suffix in the token
      or from the script log).
- [ ] CLI (`nyd adapter …`) in a terminal → the same questions, the pin may
      stay empty, the account may not.
- [ ] CLI in a pipe (`nyd adapter … | cat`) → "no terminal to ask on" with the
      field names, not a silent empty result.
- [ ] The script answers `{"error":"…"}` → the login fails with exactly that
      message, no form.
- [ ] The script returns a `result` that is missing a requested field → the
      login fails naming the missing field, no login with an empty value.
- [ ] The script repeats its form with `error: "…"` → the same form comes up
      again, the message is attached to it, and the previous answers are
      contained in the next round's `input`.
- [ ] A script that **always** sends a form → abort after 5 rounds with a
      pointer to the round limit, no endless loop.
- [ ] Escape in the form (TUI) or abort (CLI) → the login fails immediately
      with "cancelled"; a **second** connection attempt afterwards gets to the
      form again (the auth mutex does not stay locked).
- [ ] Reconnect after a 401 → the script runs again and the form comes up
      again (the value is deliberately short-lived), not the cached old value.
- [ ] Config check: `script-result` without `auth.script` **and** `auth.script`
      without a `script-result` binding are both rejected when the view is
      read — naming the missing half.
- [ ] `nyd config auth <type>` lists `script-result` among the providers;
      `nyd config build <type>` offers it in the provider menu and then asks
      for `auth.script` **exactly once**, no matter how many fields use it.

## Expired cookie in the middle of a session (Jira / Confluence)

`session_cache: until-rejected` means: the session is valid until the server
rejects it. A 401 (or an SSO bounce into the login flow) marks the client as
rejected; the next access throws it away and logs in again — with the
`command` provider the cookie script runs again in the process.

- [ ] Connect, load a list, then invalidate the cookie server-side (log out in
      the browser / end the session) → the next access reports the 401 once.
- [ ] Then reload (`r`) → the adapter logs in again and delivers data without
      `invalidate_session` having to be called by hand.
- [ ] Provider `command`: the script is run again on re-login (visible from
      the script log or from a password prompt), the old value is not reused.
- [ ] Open a page you are not allowed to see (403) → normal error message,
      **no** re-login, no second script or password prompt.

## Sort menu (`c s`) and column menu on `c c`

The sort menu is a second UI path to the same sorting as `S`; `c` is now the
chord leader for both table menus.

- [ ] `c c` opens the column menu (formerly `c`), `c s` the sort menu. A
      single `c` does nothing and waits for the second keystroke.
- [ ] The sort menu lists **all** sortable columns: the sorted ones at the top
      in sort order with `asc`/`desc`, the unsorted ones below.
- [ ] `j`/`k` move the cursor, `ctrl+j`/`ctrl+k` move the highlighted entry
      **within** the sorted block; on an unsorted entry nothing happens.
- [ ] `a`/`d` on an unsorted column appends it to the end of the sorted block,
      `0` takes it out again (it ends up at its natural position below).
- [ ] `Enter` applies: exactly **one** reload, the notification names the
      columns; `Esc` discards, the table stays unchanged.
- [ ] Sorting set with `S` is visible in the menu and vice versa — the sorting
      survives a tab switch (it is persisted as before).
- [ ] Level without sortable columns: `c s` reports "No sortable columns"
      instead of showing an empty popup.
- [ ] A view YAML with an `actions:` binding on `c` is reported as a conflict
      at load time (prefix collision with `c c`/`c s`); `force: true` still
      suppresses it.

## The record-detail pane shows every column (`o`)

The transposed follower is for reading one record completely, so it is no
longer limited to the columns the row view shows. Take any view with
`record_detail: true` (SQLite/Postgres `Rows`) or a level that has one.

- [ ] `o` opens the follower → the fields appear in the row view's order,
      with the row view's labels and formatting (dates, durations,
      `source: label`).
- [ ] `c c` on the source, deselect a column, `Enter` → the column leaves the
      table but the follower keeps it, **appended after** the still-selected
      ones. No cursor move needed: the follower repaints on apply.
- [ ] Re-order the selection in `c c` → the follower's leading block follows
      the new order, the deselected tail stays behind it.
- [ ] Select everything again → the follower is unchanged apart from the
      ordering (no duplicated field lines).
- [ ] A level with a `hidden: true` column (it is absent from the table by
      default) → the follower lists it last, with its YAML label.
- [ ] Postgres/SQLite `Rows` (no configured columns) behave as before: one
      line per record field, nothing doubled.
- [ ] `j`/`k` in the source still updates the follower; `X` still toggles
      wrapping, now including the appended fields.

## Unknown keys in `views/*.yaml` (a warning instead of silence)

Serde discards unknown keys without a word — the line sits in the file and
does nothing. They are now reported without breaking the tab.

- [ ] Add a `key: x` under a `children:` entry in `views/jira.yaml` → on
      startup **one** modal "View configuration warnings" appears with the
      path (`views.0.children.0.key`); the Jira tab loads normally and all
      rows are there.
- [ ] Remove the line again → startup without the modal.
- [ ] Add the same line while the TUI is running, via `:config jira`, and save
      → notification "Reloaded view jira.yaml — ignored unknown keys: …", the
      tab stays usable.
- [ ] A `hooks:` block (see `docs/examples/views/tasks.yaml`) triggers **no**
      warning — it is read by the host, not by the TUI.
- [ ] A real YAML syntax error behaves as before: the tab becomes `Broken`
      with an error panel, no warning modal.

## Custom columns as an enumeration (`set-column-options`)

Restrict a custom column to a closed set of values. Via the action menu or
from the CLI:

```sh
nyd <inst> do set-column-options <ID> --field column_key=<key> --field options=a,b,c
```

- [ ] Set a value set on a column with mixed values that does not cover all of
      them → the error names the offending row ids and the column stays
      unrestricted (nothing was written).
- [ ] Fix the values, set the same set again → it goes through, the message
      names the number of covered cells.
- [ ] Afterwards set a cell to a value **outside** the set → rejected, the old
      value is still there. A value from the set works.
- [ ] Clearing a cell stays allowed (empty = "unset", not a violation).
- [ ] In the edit form (the `edit-cells` action bound in the view) the column
      appears as a **select** with exactly those values; an unrestricted
      custom column next to it stays a text field.
- [ ] "Nothing" can be chosen in the select (the empty `(none)` state) → the
      cell is cleared.
- [ ] Set `options` to empty → the column is unrestricted again, arbitrary
      values work.
- [ ] Set a set containing a word on a `number` column → rejected (options
      have to match the `value_type`).
- [ ] Whitespace and duplicates in the set (`1 , , 2 , 1`) are trimmed,
      deduplicated and stored without blanks.

## Stoat: channel whose last message was deleted

The dead `last_message_id` used to keep the channel permanently unread.

- [ ] Open a channel whose last message was deleted: the list ends on a
      `[deleted message]` row at the chronologically correct position.
- [ ] The cursor lands right on it when opening (`cursor_on_open`) and the
      bell in the tab bar disappears **without** a keystroke.
- [ ] After a TUI restart the channel stays read (the ack went through
      server-side, not just locally).
- [ ] On the tombstone row, `edit`/`delete`/reaction/download fail with "this
      message was deleted" instead of a 404.
- [ ] Preview/detail of the same row shows the same stand-in, no error.

## View scripts on a reload hook (`ctrl+h` in the script menu)

The same script contract as `:script`, only the TUI pulls the trigger after a
load instead of the user. The point of the test is the loop protection: a
script that reloads its own view must not restart itself.

Preparation — a `commands`-mode script in the view's script directory that
appends a line to a log file and hands `reload` back to the TUI:

```python
#!/usr/bin/env python3
# mode: commands
import json, os, sys
with open("/tmp/nyd-hook.log", "a") as f:
    f.write("fired\n")
with open(os.environ["NYD_OUTPUT_FILE"], "w") as f:
    json.dump({"commands": ["reload"]}, f)
```

- [ ] `:script` → cursor on the script → `ctrl+h` opens the picker `Hook ·
<name>` with `none` (marked) and `reload`. Picking `reload` reports
      "Script '…' now runs after the view's rows (re)loaded".
- [ ] The menu entry now carries both bindings as a suffix, e.g. `[x]
[reload]`; a script without a chord shows only `[reload]`.
- [ ] `r` on the view: the log grows by **exactly one** line per reload — the
      `reload` the script itself emits does **not** fire the hook again.
      Watch it a few seconds; the count must stand still afterwards.
- [ ] Drill into a child level and back: the hook fires on the drill-down load
      too (same script directory only if the view path matches — a deeper
      level has its own scope, so it stays silent there).
- [ ] Pull the plug on the load (no connection / an adapter error): the hook
      does **not** run on a failed load.
- [ ] With a split open, reloading the **unfocused** pane fires that pane's
      hook, not the focused pane's.
- [ ] `ctrl+h` on an `interactive` or `capture` script is refused with "Cannot
      hook '…': …" — nothing is stored.
- [ ] Re-open `ctrl+h`, pick `none`: "Hook removed from script '…'", the
      suffix disappears, `r` no longer grows the log.
- [ ] Restart the TUI: the binding is still there (it lives in the DB, not in
      the YAML).
- [ ] Delete the script with `ctrl+d` and create a new one with the same name:
      it starts **without** a hook (no orphan row left behind).
- [ ] On a terminal without the kitty keyboard protocol, check whether
      `ctrl+h` arrives at all — some terminals deliver it as `backspace`. If
      so, rebind `script_menu.edit_hook` in `tui.yaml`.

## View scripts on a load hook (rows patched before they land)

The other half of `ctrl+h`: the script sees the rows on their way in and hands
back cell values instead of commands. The point of the test is that the value is
right on the **first** frame and that no extra load happens.

Preparation — a `commands`-mode script in the view's script directory that
stamps a value onto every row it is given and logs each run:

```python
#!/usr/bin/env python3
# mode: commands
import json, os, sys
with open(sys.argv[1]) as f:
    payload = json.load(f)
with open("/tmp/nyd-load-hook.log", "a") as f:
    f.write(f"{len(payload['rows'])}\n")
cells = {row["id"]: {"<a column key of this level>": "PATCHED"} for row in payload["rows"]}
with open(os.environ["NYD_OUTPUT_FILE"], "w") as f:
    json.dump({"cells": cells}, f)
```

- [ ] `ctrl+h` on the script now offers `none`, `reload` **and** `load`. Picking
      `load` reports "Script '…' now runs on the rows before they reach the
      table"; the entry gets the suffix `[load]`.
- [ ] `r` on the view: every row shows `PATCHED` **immediately** — no flicker
      from the real value to the patched one, and the log grows by exactly one
      line per reload.
- [ ] `s` (sort) on that column sorts by the patched value, and a fuzzy filter
      on it finds the patched rows — the patch is in before sorting/filtering.
- [ ] Patch a column that is configured in `columns:` but has **no** stored
      value on any row: the value appears anyway (the field is added, not
      skipped).
- [ ] Answer with a number instead of a string (`{"days": 4.5}`) on a
      `kind: number` column: it renders as `4.5`, right-aligned like a number.
- [ ] Answer with an id that is not in this load (`{"cells": {"NOPE-1": …}}`):
      one message "… row id(s) not in this load — ignored", the other rows
      still patched.
- [ ] Answer with `{"commands": ["reload"]}` from a `load` hook: refused with a
      message, and **no** reload happens (the log stands still).
- [ ] Answer with nothing / `{}` / a file the script never wrote: the rows show
      their unpatched values, no error.
- [ ] Let the script exit non-zero: an error notification, rows unpatched, the
      view still usable.
- [ ] Bind the **same** script to `reload` instead: the `cells` are ignored
      there (that hook executes commands), which is the honest way round —
      one script, one hook.
- [ ] Bind two scripts to `load` on the same level: they run in name order and
      the second sees what the first wrote (patch the same column from both and
      the alphabetically last one wins).
- [ ] Drill into a child level: the hook stays silent there (its own scope).
- [ ] Failed load (no connection / adapter error): the hook does not run.

## A load hook decides the row order (`order`)

The third thing a `load` hook may answer with: the sequence the rows are shown
in. The point of the test is that the script order shows up on the first frame
and that the user's own sort still wins.

Preparation — a `commands`-mode script on the `load` hook that reverses what the
adapter delivered:

```python
#!/usr/bin/env python3
# mode: commands
import json, os, sys
with open(sys.argv[1]) as f:
    payload = json.load(f)
order = [row["id"] for row in reversed(payload["rows"])]
with open(os.environ["NYD_OUTPUT_FILE"], "w") as f:
    json.dump({"order": order}, f)
```

- [ ] Sort menu (`c s`), take **every** column out of the sort (`0`), `Enter`.
      Then `r`: the rows come up reversed on the first frame — no flicker from
      the adapter order into the script order.
- [ ] Shorten the answer to the last row's id only (`{"order": ["<last id>"]}`):
      that one row sits at the top, everything else keeps its original relative
      order behind it.
- [ ] Name an id that is not in this load: one message "… ordered row id(s) not
      in this load — ignored", the rest still ordered.
- [ ] Name the same id twice: one message "… named twice in `order` — first
      mention kept", and the row sits at its first position.
- [ ] Answer with a malformed `order` (`{"order": {"a": 1}}`, or a list of
      numbers): one error message, the rows keep the adapter's order.
- [ ] `c s` → sort by any column → `Enter`: the message "`order` ignored — this
      view is sorted by column …" appears and the table follows the **column**,
      not the script. `r` repeats the message; the sort stays.
- [ ] `c s` → `0` on that column → `Enter`: the script order is back on the
      next load.
- [ ] Bind the same script to `reload` instead (or run it by hand from the
      menu): "Script output has `order` — ignored (only a `load` hook paints
      and orders rows)", and the order does not change.
- [ ] One script answering with `cells` **and** `order` (patch a column, then
      order by the patched value): both land in the same load, one frame.
- [ ] Two scripts on `load`, both answering with `order`: they run in name
      order, so the alphabetically last one decides the final sequence.
- [ ] On a paginated level: the order applies within the page; paging forward
      re-runs the hook on the new page and does not pull rows across pages.
- [ ] The cursor after a reload sits on the same **row** (by node id), not on
      the same index — a reordering load must not silently move the selection
      to another ticket.

## Task time window, coloured by a load hook

A task's `not_before` / `due` edited in the frontmatter, shown as From / Due,
and painted by
[`docs/examples/scripts/time_window.py`](examples/scripts/time_window.py) on
every load path of a tree: the whole eager tree, a lazily expanded parent, and
the single row patched after an editor save.

Preparation: the script in `scripts/tasks/task_item/` (and, for the flat list,
a link in `scripts/tasks/task_flat/`), bound to `load` via `ctrl+h` in each
level's script menu. `window-pending` and `window-overdue` defined under
`theme.styles` in `tui.yaml`. The From / Due columns in `views/tasks.yaml`.

- [x] Start against an existing `tasks.db` without the two columns: the schema
      sync adds them, every task is still there.
- [x] `e e` on a task: the buffer shows the time-window hint and the
      `not_before:` / `due:` lines with the stored values (empty when open).
- [x] `due: friday 17:00` and `not_before: 2026-10-15` save; the Due column
      shows the date, `e e` shows them back as written (a bare date stays
      bare, a time keeps its time). Run 2026-10-02 the other way round
      (`not_before: friday`, `due: 2026-10-15 17:00`): on a Friday, `friday`
      resolves to the next week's Friday and comes back as the bare date
      `2026-10-09`; the due time stays `17:00`.
- [x] `not_before` after `due`: the save is refused with a message, and neither
      the window nor the other frontmatter fields changed.
- [x] Clear a line (`due:` with nothing after it): the column empties.
- [x] A task with `not_before` in the future, two levels deep: yellow. A task
      with `due` in the past and status todo, two levels deep: red.
- [x] The same overdue task set to done or cancelled: no colour. A task inside
      its window: no colour.
- [x] `e e` → status done on a red task → `:wq`: the red is gone at once,
      without `r`. Back to todo: red again at once.
- [x] Collapse a parent, restart, expand it lazily: its coloured children are
      coloured on the expansion itself.
- [x] Flat list (`t l`): the same rows carry the same colours.
- [x] The cursor on a coloured row shows the style's `selected` variant, not
      the plain surface colour.
- [x] A second script on the tree level answering with `order`: one message
      "`order` ignored — a tree orders rows under their parent", the tree keeps
      its shape, the colours still land.
- [x] Filter `[due, <, today]` in `Q`: only tasks with a past due date.

## Recurring tasks (`recur:`)

Completing a task with a rule creates its successor; reopening withdraws it
again while it is untouched. Preparation: the Recur column in
`views/tasks.yaml` (as in the example view).

- [x] Start against an existing `tasks.db` without `recur` / `series_id`: the
      schema sync adds them, every task is still there (run 2026-10-02 on a copy
      of the real DB through the CLI: 1617 tasks before and after).
- [x] `a`: the buffer shows the recur hint and an empty `recur:` line.
      `recur: daily at 08:00, due +4h` without a window saves; From is the
      next 08:00, Due four hours later, the Recur column shows the rule as
      written.
- [x] The same with an explicit `not_before:` in the buffer: the written
      window wins.
- [x] `recur: whenever` (new and `e e`): the buffer reopens with the parser's
      message on the `recur:` line; nothing else changed.
- [x] `e e` → status done on a recurring task → `:wq`: a new `todo` sibling
      with the same description, priority, tags and rule appears at once
      (also at top level), with the next window.
- [x] Reopen that done task (`e e` → todo): the untouched successor disappears
      at once; the message is plain "Task updated".
- [x] Close it again, edit the successor (e.g. priority), reopen the first:
      both stay open and the message says the next occurrence stays.
- [x] `Ctrl+n` tree editor, `[ ]` → `[x]` on a recurring task: the successor
      appears without `r`.
- [x] `3d after done`: done at 19:20 → From is 19:20 three days later.
- [x] Clear `recur:` on the open task, close it: no successor.
- [x] `nyd adapter tasks:flat ls -o json` shows `recur` on the rows.
- [x] A recurring task with a done and an open child (the open one with a
      child of its own): `e e` → done → the successor appears with both
      children copied, the done one still done, the grandchild under the
      copy.
- [x] The same with `, subtasks open`: only the open child and its subtree;
      with `, subtasks none`: no children; with `, reopen`: every copy `todo`.
- [x] A child with a From one hour after the mother's: the copy's From is one
      hour after the successor's.
- [x] Reopen the first task: successor and copies disappear at once. Again
      with a copied child ticked off first: everything stays.

Run 2026-10-04 in the isolated TUI (built-in editor), subtask items: all as
written; the successor appears collapsed at once, a reopen with a touched copy
says the next occurrence stays. The fixtures (four mothers with a done child
and an open child with a grandchild) and the "ticked off" copy were written
straight into the DB copy, the closing and reopening went through `e e`.

Run 2026-10-03 in the isolated TUI (built-in editor): all items as written.
A save that sets `recur: 3d after done` and `status: done` together uses the
new rule for the successor (exactly three days after the save, no Due).

## A script on the `row_change` hook (the cursor moved)

The third hook: it fires from navigation, not from a load, runs detached, and
may answer with nothing. The point of the test is that it fires **once** per
resting row, that it names both rows, and that a slow or broken script never
gets in front of the frame.

Preparation — a `background`-mode script on the `row_change` hook of any level
with more than a handful of rows, appending one line per run:

```python
#!/usr/bin/env python3
# mode: background
import json, os, sys, time
with open(sys.argv[1]) as f:
    payload = json.load(f)
rc = payload["row_change"]
with open("/tmp/nyd-row-change.log", "a") as f:
    f.write(f"{time.time():.3f} {os.environ.get('NYD_SCRIPT_HOOK')} "
            f"{rc['previous_index']} -> {rc['next_index']} {rc['next_id']}\n")
```

- [ ] `ctrl+h` in the `:script` menu offers **row_change** next to reload and
      load, described as "when the cursor lands on another row"; the entry then
      carries a `[row_change]` suffix.
- [ ] Enter the level: the first selection is a change, so one line is written
      with `previous_index` **null** and `NYD_SCRIPT_HOOK=row_change`.
- [ ] `j` once, wait: one further line, `3 -> 4` naming both rows.
- [ ] Hold `j` through twenty rows: **one** line, from the row the burst
      started at to the row it ended on — not twenty. The list scrolls at full
      speed while it is held; nothing stutters per row.
- [ ] `j` then `k` back within the settle delay: no line at all — the pane
      never reported the row in between.
- [ ] `r` on the same row (a reload that keeps the cursor): no line. Identity
      is the node id.
- [ ] `c s` → sort by a column so the selected row moves to another index: no
      line either.
- [ ] Set `script.row_change_delay_ms: 1000` in `tui.yaml`, restart: a single
      `j` writes its line a second later; holding `j` writes nothing until the
      keys stop.
- [ ] Click a row with the mouse, and jump to one with the jump mode: both
      count as row changes — the detection sits in the loop, not in the key
      handler.
- [ ] Leave the tab and come back onto the unmoved cursor: no line. Move
      inside a split's other pane and back: each pane remembers its own row.
- [ ] A level whose load comes back empty: no line, and re-entering it later
      fires again with `previous_index: null`.
- [ ] Make the script sleep 3 s and hold `j`: the TUI stays responsive
      throughout, and only one child is alive at a time — the log shows the
      runs one after another, the last one for the row the cursor rests on.
- [ ] Make the script exit non-zero with something on stderr: one notification
      quoting the tail of it. Move the cursor ten more times: the identical
      message is **not** repeated ten times.
- [ ] Fix the script: the next row change reports nothing at all (no success
      notice per cursor move).
- [ ] Try to bind a `# mode: commands` script to `row_change`: refused with "a
      row_change hook may not answer with commands". `interactive` and
      `capture` are refused as for the other hooks.
- [ ] A `# scope: table` header on the hook script: the payload carries `rows`
      **and** the `row_change` block; with `# scope: filtered_set` the block is
      the only thing naming the cursor.
- [ ] Nothing of the script's stdout reaches the terminal — no paint artefacts
      in the table while it runs.

## A script declares its own payload scope (`# scope:`)

The level's `scope:` setting says what a script is handed; a `# scope:` header
in the script itself overrides that for this one script. The point of the test
is that all three run paths agree — a script that gets a different payload
depending on how it was started is broken from the menu.

Preparation — a script in a level whose configured scope is `node`, which just
writes its payload out:

```python
#!/usr/bin/env python3
# mode: commands
# scope: table
import json, os, shutil, sys
# argv[1] is the *path* to the payload file, not the JSON itself.
shutil.copy(sys.argv[1], "/tmp/nyd-scope.json")
with open(os.environ["NYD_OUTPUT_FILE"], "w") as f:
    json.dump({"commands": []}, f)
```

- [ ] Run it from `:script`: the file holds `{"rows": [...]}` with **every**
      visible row, not the `{"node": …}` the level would have handed over.
- [ ] Bind a chord (`ctrl+s`) and run it that way: same payload.
- [ ] Bind it as a `reload` hook (`ctrl+h`) and reload: same payload again.
- [ ] Remove the header, re-run all three ways: the payload falls back to the
      level's setting (`{"node": …}`). Scripts written before the header
      existed keep working unchanged.
- [ ] `# scope: filtered_set` gives the filtered set, `# scope: node` the
      single node — also on a level configured as `table`, i.e. the header
      narrows as well as widens.
- [ ] A garbage value (`# scope: nonsense`) is ignored, the level decides.
- [ ] The script **directory** and the chord stay tied to the level: the
      header only moves the payload, the script does not migrate to another
      view's folder.

## A computed column maintained by a reload hook

The combination: a `scope: table` script on a `reload` hook computes a custom
column for the rows that are on screen and writes them back in one go with the
`set-cells` collection action. Use a throwaway custom column for the test.

- [ ] Reload the view: only the **visible** rows are computed. Rows that the
      current query does not show are untouched — check a row that scrolled
      out of the query and see that its cell keeps its old value.
- [ ] The script diffs against the cell values in its own payload: with the
      view already up to date it writes **nothing** and hands back
      `{"commands": []}` — no reload, no flicker.
- [ ] Change a source value so one row goes stale, reload: exactly that one
      cell is written, the notification names the count, and the view reloads
      once. A second reload right after is a no-op (the loop settles).
- [ ] An empty payload (a query with no hits) still writes the answer file —
      `{"commands": []}` — instead of leaving the TUI waiting.
- [ ] Switch to a query showing a different row set: the cells of the newly
      visible rows are refreshed by the very load that shows them; the
      previously visible rows keep their stored values.
- [ ] A failing write (a value that violates the column's `value_type`) leaves
      **all** cells unchanged — `set-cells` is all-or-nothing — and the error
      names the offending row.

## The load banner on every tab (`Loading… (3s)`)

The engine counts the fetches it has out per tab, so a tab reports that it is
loading even when its adapter never publishes a status of its own. Test on a
slow remote tab (Jira, Taiga, Confluence) — a local one finishes too fast to
watch.

- [ ] Reload a slow tab: the banner line appears with a **second counter that
      advances** while the fetch runs (`Loading… (1s)`, `(2s)`, …) and
      disappears the moment the rows land. It also ticks while the tab sits
      untouched — no keypress needed to move the number.
- [ ] The same on a failed load: kill the connection first, reload, and the
      banner gives way to the error rather than counting forever.
- [ ] A fast local tab (tasks, SQLite) does **not** flash a banner — it is done
      inside the grace period.
- [ ] Drill into a slow child level: the banner runs for that fetch too.
- [ ] On a tab whose adapter reports its own state (Postgres, SQLite over a
      tunnel, the calendar), the richer line still wins — a label, a timeout
      countdown (`(3s/30s)`) or a percentage, **not** the generic `Loading…`,
      and never both at once.
- [ ] `notifications.load_banner: global` moves the generic line to the shared
      bar with the tab's name in front, and two tabs loading at once collapse
      to `2 tabs loading… (4s)`. With `off`, no line appears anywhere while the
      load still runs normally.
- [ ] An `auto_connect: never` tab shows `Loading…` while connecting, not the
      "press the key to connect" hint, and reverts to the hint if the load
      fails.

## The fuzzy-input keys read the config (`common.fuzzy_filter_*`)

They used to be hardcoded in the view, which made the config look like it
worked. Test on any tab with a `fuzzy_filter` action.

- [ ] With the defaults untouched, the filter behaves as before: `enter` closes
      the input and keeps the filter, `ctrl+u` wipes the query but stays in the
      input, `esc` on a filled query wipes it, `esc` on an empty one closes the
      input and restores the tree shape.
- [ ] Set `common.fuzzy_filter_cancel: ctrl+q` in `tui.yaml`, restart, open the
      filter: `ctrl+q` cancels and **`esc` does nothing at all** (the keystroke
      is simply ignored, the input stays open).
- [ ] Type into the filter afterwards — the letters still arrive; only the
      three bound keys are intercepted.
- [ ] Bind cancel to a plain letter (`common.fuzzy_filter_cancel: x`) and
      confirm the documented consequence: `x` fires instead of being typed into
      the query. Undo afterwards.

## Mouse: selection and clicking (`mouse` cargo feature)

Build and install the default binary — the feature is on by default.

### Window-local selection

The point of this part is the **clipping**: a drag must never leave the box it
started in.

- [x] Open any popup with enough text in it (the shortcut overview on `o s`,
      the saved-filter picker on `q`, a script menu). Drag the mouse from
      inside the popup **out over the table behind it** and release: the
      highlight stays inside the popup's frame, no row of the table behind it
      is tinted, and the copied text contains popup lines only.
- [x] Same drag, but drag _upwards/backwards_ past the anchor: the same text
      is selected, in the same order.
- [x] Drag inside a content pane in a split layout: the selection stops at the
      pane's focus border and does not bleed into the neighbouring pane.
- [x] The copied text has no panel padding on it — paste it somewhere and
      check that the lines start at the first real character and carry no
      trailing spaces. Blank rows at the end of the selection are dropped.
- [x] Hold `Alt` while dragging: the selection is a **rectangle** (a column
      block), not flowing text. Useful for taking one table column.
- [x] A row with a wide character in it (a tree glyph, an emoji, a CJK title)
      survives the round trip — pasted, it looks like what was on screen.
- [x] Press any key after selecting: the highlight disappears. (A highlight
      left behind over a list that has since scrolled would be a lie.)
- [x] Click once somewhere outside every panel: the old selection is dropped
      without anything else happening.
- [x] Over SSH (no system clipboard reachable on the remote): the selection
      still lands in the clipboard of the machine you are sitting at, via
      OSC 52. Measured without an SSH hop by starting the TUI with no desktop
      connection at all, and recording what the program writes to its
      terminal: the same drag that fills the desktop clipboard on a normal
      start emits nothing there and instead sends one `OSC 52` sequence whose
      payload decodes to exactly the selected text, wide tree glyphs
      included. The order is visible in the same two runs — with a desktop
      clipboard in reach not a single OSC 52 goes out, because the first path
      already succeeded.
- [x] If **no** path works at all, exactly one notification appears —
      `Could not reach the clipboard` — and nothing else. Half measured, half
      tested, because the second half cannot be arranged around a running TUI:
      the OSC 52 fallback only fails when the write to the terminal itself
      fails. The first half is the box above — with no desktop clipboard in
      reach the copy still succeeds over OSC 52 and stays silent. For the
      second, `osc52_copy` now takes its sink as a parameter, so a writer that
      refuses everything stands in for a terminal that is gone: the copy then
      reports the loss instead of swallowing it. That it is reported once and
      only once is the wiring — both call sites act on `Some(false)` alone,
      and success is silent by design.

### Clicking tabs and panes

One button does two jobs, so the first thing to check is that they stay apart.

- [x] Click a **main tab** label: the tab switches, exactly as its number key
      would — same view, same focus, same bars.
- [x] Click the **active** tab: nothing happens, no reload, no flicker.
- [x] Click a **sub-tab** of the active view: it switches and, if that view has
      not been loaded yet, it loads — the same thing its key does.
- [x] Click the **padding** around a tab label: the two spaces a label is drawn
      with belong to its button, so this still switches to that tab — there is
      no dead gap between two labels. Only past the **last** label is the bar
      dead: nothing switches there. Either way it is not one big button.
- [x] A tab whose label carries an icon or an emoji: clicking the label's last
      character still hits that tab and not its neighbour.
- [x] In a split layout, click into an **unfocused pane**: it takes the focus,
      the focus border moves, and the action bar switches to that pane's
      shortcuts. The keys then act on it.
- [x] Press the mouse inside a pane, drag a few cells, release: that is a
      **selection**, not a click — the focus does not jump and no tab changes.
- [x] Open a popup (`o s`), then click a tab behind it: the popup keeps the
      input and nothing switches — the same refusal the number key gets.

### Clicking rows and column headers

The row a click lands on has to be the row that was drawn there — the geometry
comes from the paint, so the interesting cases are the ones where a row is not
one line tall or not flush with the top edge.

- [x] Click a row in a plain table: the cursor moves there and the preview /
      record detail follows, exactly as walking to it with `j` would.
- [x] Click the row the cursor is already on: nothing reloads and nothing
      flickers.
- [x] In a **tree** view with folded and expanded nodes, click a row far down:
      the cursor lands on that row, not on a row counted off the top edge.
- [x] In a view with **multiline rows** (a chat log, a long-text column), click
      the _second_ line of a row: it selects that row, not its neighbour. The
      cursor **band**, though, is only ever the row's first line: a click on a
      continuation line moves the highlight to the line above it, which reads
      like a miss until you notice the row is the one you clicked.
- [x] With **smooth scrolling** on, scroll so the top row is half cut off, then
      click the row below it: still the right row — the clipped lines above
      are not counted twice. The cut row itself still answers a click on the
      one line of it you can see, and selecting it pulls it back in whole.
- [x] Click a **group header** row (a grouped view): the cursor lands on the
      nearest selectable row, the same place `j` stops — it never sits on the
      header.
- [x] Click into the **empty space** below the last row: nothing moves.
- [x] **Double-click** a row: it does what `Enter` does there — drills into a
      tree node, opens a message, whatever the view binds. A slow second click
      (over ~0.4 s) does not; three fast clicks activate once, not twice.
- [x] Click a **column header**: the table sorts by it ascending, a
      notification names the column — by its column name, which can differ from
      the header label — and the header shows the arrow. Click it again:
      descending. A third time: the sort is cleared and the row order is the one
      from before. Note that the arrow widens the header cell, so the hit zones
      of the headers beside it shift by a column.
- [x] Sort by one column via header click, then by a second: the second is
      added, the first is kept — the same additive behaviour as `S` and the
      sort menu (`c s`). Open `c s` afterwards and it shows both.
- [x] Click a header of a column the adapter cannot sort on: nothing happens —
      in particular the cursor does not jump to a row.
- [x] In **card mode** (no header row), click anywhere in a card: the card is
      selected, nothing tries to sort — including the topmost line on screen,
      the one a table would have spent on its header.

### Word and line selection

What the terminal used to do with a double and a triple click, now done by the
app — and clipped to the window under the pointer like every other selection
here.

- [x] Double-click a word in a preview or detail pane: the word is highlighted
      and on the clipboard, ready to paste elsewhere.
- [x] Double-click a ticket key / a path / a URL: it comes out **whole**, not
      cut at the `-`, the `/` or the `:`.
- [x] Double-click a word inside quotes or brackets: the quotes and brackets
      stay behind.
- [x] Double-click a blank cell or a tree connector: nothing is selected and
      nothing is copied. On a foldable tree row the connector is part of the
      fold zone, so the row toggles once — that is the marker's doing, not a
      selection.
- [x] Double-click a word near a popup's edge: the selection stops at the
      edge — it does not read on into the table behind the popup.
- [x] **Triple-click** any line: the whole line is selected without the panel's
      padding, and copied.
- [x] Triple-click a **table row**: the row's text is selected — the third
      click selects even where the second one opens.
- [x] Double-click a table row: it still opens (`Enter`), it does not select a
      word. Same for a popup entry: it is still picked — the first click walks
      the popup's cursor to the row under the pointer, the second presses
      Enter on it, and the clipboard is untouched either way. Which popups
      this covers is worth knowing: only the three that register their rows
      (the searchable popup, which-key and the shortcut menu). A popup that
      registers none — the sort menu is one — is hit as chrome, where the
      second click is deliberately left to the text, so an entry there is
      **not** picked by a double click.
- [x] Click once somewhere else afterwards: the highlight goes away.
- [x] Click four times fast on the same cell: the run starts over at a single
      click instead of escalating further.

Holding a multi-click shows its unit, and dragging out of it keeps that unit:

- [x] **Double-click and hold** in a preview or detail pane, without moving:
      the word is highlighted while the button is down.
- [x] **Triple-click and hold** there: the whole line is highlighted.
- [x] Double-click and hold on a **blank** cell: nothing is highlighted, no
      stray tinted cell.
- [x] Double-click a **table row** fast: it opens as before, with no word
      flashing up first. Same for a popup entry. Measured by holding the
      second press down and reading the screen while it is: exactly one cell
      carries the press tint — the one under the pointer — and no word-shaped
      run anywhere. On release the row opens and the entry is picked, with the
      clipboard still holding what it held before. With `highlight_press` at
      its default there is not even that one cell.
- [x] **Double-click and hold**, then drag sideways: the selection grows word by
      word — the word you pressed in stays whole, and so does the one under the
      pointer, even with the pointer in the middle of it.
- [x] Keep dragging back past where you started: the selection shrinks the same
      way and ends up exactly where it began, still whole words.
- [x] Drag onto a blank gap between two words: the copied text ends at the last
      word, without a trailing space. The highlight tints the gap cell the
      pointer sits on, so it reads one cell wider than what is copied.
- [x] **Triple-click and hold**, then drag down a few rows: whole lines are
      taken, edge to edge of the pane, not a ragged block. The anchor row grows
      with the first drag: standing still it is trimmed to its text, dragged it
      runs the full panel width like every other line of the block.
- [x] Release either drag: the text is on the clipboard, in the shape that was
      highlighted.
- [x] Press once and drag as usual: still character by character — the plain
      drag is unchanged.
- [x] Right after releasing a word drag, click once: it counts as a single
      click again (it does not escalate to a line).

### The fold marker

Only the run in front of a foldable row's label folds it: indentation, box
connectors and the `▶` / `▼` arrow. A single click there is the same toggle
`Enter` performs on that row.

- [x] Click the `▶` of a collapsed tree row: it unfolds, and the cursor is on
      it afterwards — including when it was not the selected row before.
- [x] Click the `▼` of the row you just unfolded: it folds again.
- [x] Click the box connector (`└──`) or the indentation in front of a **child**
      row's arrow: it toggles too — the whole run counts, not just the arrow.
- [x] Click the label **text** next to the arrow: the row is only selected, it
      does not fold.
- [x] Click the indentation in front of a **leaf** (a row that cannot expand):
      the row is selected, nothing folds and nothing flickers.
- [x] Fold a row whose subtree is long, so the rows below jump up, and click the
      marker of the row now under the pointer: it toggles that row — the
      geometry is the one of the frame you are looking at.
- [x] Move the label column sideways so the arrow lands on a different x: the
      marker goes with it. Measured by hiding, in the column popup, the four
      columns that sit in front of the tree column — the connector run slid
      seventeen cells to the left, the arrow folds at its new x, and a click at
      the old one lands in the label text and only selects. Horizontal
      **scrolling** cannot be used for this: it is gated on the column cursor,
      which no tree level turns on, and narrowing the window shrinks the
      columns instead of panning them.
- [x] A foldable row is always exactly one line high, so neither way of
      producing a half-row can arise on it: multi-line rendering — a
      `row_layout`, a `card:` block, long-text mode (`v`) — is refused in tree
      mode, and smooth scrolling can only clip a row that is taller than one
      line. Measured on the tree with a `long_source` wired onto the label
      column: the hint flips to `v short`, and every row stays one line; with a
      `card:` block on the same level the toggle is not offered at all. The hit
      test is written for the case anyway — it asks the painted geometry
      whether the line is a row's first — so the guarantee does not rest on
      the configuration alone.
- [x] Double-click a fold marker fast: the row toggles **once** and stays that
      way — it does not spring back.

### The breadcrumb line

Only shown once you are drilled into a level. Each crumb goes back to that
level, running the same ascent `Backspace` runs.

- [x] Drill two levels deep (twice `Enter` on a row that has children) and
      click the **middle** crumb: exactly one level up, not all the way out,
      and the cursor sits on the row you drilled from again. What comes back
      with it is the selection, not the view: a level the wheel had panned
      down reopens at whatever offset the restored selection implies, not at
      the offset you left. The back key restores exactly as much and no more,
      which is the promise the crumb has to keep.
- [x] Click the **root** crumb: you are back at the top level, in the state the
      back key leaves it in. Measured against the key rather than against an
      expectation: the screen after the click and the screen after `Backspace`
      from the same level are byte for byte the same capture. It had to be
      measured on a copy of the SQLite view with `back: null` taken off the row
      level, because the shipped config forbids the ascent there — and the
      state both ways lead to shows why it does (see the next box).
- [x] Drill into a level that sets `keybindings: { back: null }` — the SQLite
      row level is one — and look at the path: every crumb above the level on
      screen is **dim**, and clicking one does nothing. A level the back key
      cannot leave must not be left by a click either: a coupled split pane
      _is_ the parent row's list, so walking it one level up turns it into a
      second copy of the list it hangs off, with back dead in both panes and
      only `w q` to clear it. Both halves measured: on the shipped level the
      root crumb is painted in the dim colour the separators use while the two
      `up = 0` crumbs keep theirs, a click on it leaves the screen unchanged,
      and `Backspace` and `h` are equally dead; with `back: null` removed from
      the copy the same crumb turns accent-coloured and climbs — into exactly
      the two-identical-panes state the guard exists to prevent.
- [ ] **Login-blocked:** the same on the mail message list, the other level
      that must not be climbed. It guards itself twice over — its action chains
      send `backspace` and `h` to `window.close`, _and_ it sets
      `keybindings: { back: null }` — so the rule measured on the SQLite level
      applies unchanged and its crumbs have to be dim. Only the confirmation on
      screen is missing, and that needs a reachable account. (An action chain on
      its own would not be enough: it shadows the _key_, not the action, and the
      climb gate reads the binding.)
- [x] Click the **last** crumb (the level you are on) and the child-type crumb
      behind it: nothing happens, nothing reloads.
- [x] Click a **separator** (`›`) between two crumbs: nothing happens.
- [x] Drag across the whole path and release: the breadcrumb text is copied and
      the selection stays on that line — it is not trapped in one crumb and
      does not reach into the table below. Dragging on past the last crumb
      adds no trailing spaces to what is copied.
- [x] Narrow the terminal until the path is cut off: the crumbs still on screen
      work, and clicking past the end of the line does nothing. Measured down
      to a twelve-column window, where only the root crumb survives whole: it
      still climbs, while the crumb the cut runs through stays as inert as any
      other `up = 0` crumb. The second half holds at full width — a click past
      the last crumb leaves the screen byte for byte unchanged; once the path
      is cut there is no past-the-end left to click.
- [x] At the top level there is no breadcrumb line at all — clicking that row
      hits whatever is drawn there instead.

### Popup modality

A popup owns the input. For the mouse that means the same refusal the keys
already get, everywhere outside the panel.

- [x] Open a popup (`o s`, `q`, the sort menu `c s`) and click a **tab** behind
      it: nothing switches.
- [x] Click a **row of the table** behind it: the cursor does not move, no
      preview loads, nothing drills.
- [x] Click a **column header** behind it: nothing sorts.
- [x] Click an **unfocused pane** behind it in a split layout: the focus stays
      where it is. Nothing on screen moves, and after the popup closes the next
      `j` still walks the pane that had the focus before it opened.
- [x] Click a **breadcrumb** behind it: the level does not change — not even
      the root crumb, the one crumb that would act.
- [x] Wheel over the table behind it: the popup's own list scrolls; in
      particular the pane under the pointer does not take the focus.
- [x] Wheel over the **tab bar** behind it: the tabs do not walk.
- [x] Selecting still works: drag across the table behind the popup and
      release — the text is copied. Double-click a word there: it is selected
      (behind a popup even the second click is free, since nothing there acts).
- [x] The popup itself is unaffected: its entries still take a click, a double
      click still picks. **Not everywhere, though:** the sort menu (`c s`)
      registers no clickable regions at all. Its cursor never leaves the first
      column however often you click an entry, and a double click there selects
      the word as text instead of picking it. The popups built on the menu list
      — the shortcut menu, the tag picker — take both.
- [x] Close the popup (`Esc`) and click the same spot again: now it acts.
      Clicking outside is _not_ a way to close the popup.
- [x] Hold a chord until the **which-key** panel appears and click the table:
      nothing happens there either — the chord is still waiting for a key.

### Clicking popup entries

The cursor is walked to the clicked row with the popup's own arrow keys, so
what has to hold is that it lands on the row under the pointer no matter what
sits above the list. Take a popup that _has_ a cursor — the shortcut menu
(`o k`), the tag picker (`T`), a filter picker. The sort menu (`c s`) looks
like one of them but answers no click at all, and the shortcut overview
(`o s`) is a read-only panel: it has no cursor either.

- [x] Open the shortcut menu (`o k`) and click an entry well below the cursor:
      the cursor lands on that entry, not one offset by the heading.
- [x] Type into the popup's filter first, then click a row of the narrowed
      list: it selects the row you clicked, counted in the _filtered_ list.
- [x] Scroll a long popup list down a page, then click the top row: that row,
      not the first entry of the unscrolled list.
- [x] **Double-click** an entry: it is picked, exactly as `Enter` would — an
      entry the cursor was not on included, where the first click walks the
      cursor there and the second picks it. Take a popup that has something to
      pick: the tag picker toggles the tag, and the row behind the popup grows
      the marker. The shortcut menu is not one of those — it binds keys
      (`C-n bind`, `C-u replace`) and has no `Enter` action, so nothing there
      is picked by key or by mouse.
- [x] Click the entry the cursor is already on: nothing happens.
- [x] Hold a chord (`o`, `w`, …) until the **which-key** panel appears and
      click one of its rows: nothing happens — and in particular the table
      behind the panel does not move its cursor.
- [x] Drag across two entries of a popup list: the selection spans both lines
      and stays inside the popup — it is not trapped in the single row the
      drag started on.

### The wheel

- [x] Wheel over an **unfocused** pane in a split layout: that pane scrolls and
      takes the focus with it, so the arrow keys carry on where the wheel
      stopped.
- [x] Wheel over the **tab bar**: it walks through the tabs, down = next, and
      wraps the way the tab keys do.
- [x] Wheel over a popup: the popup's list scrolls, not the table behind it.

The wheel pans the view (`mouse.wheel: view`, the default) — take a table
longer than the pane for these:

- [x] Put the cursor on a row in the middle, wheel **down** one notch: the
      content moves up by three rows and the **highlight stays on its row** —
      it slides up the screen with the row, it does not walk down the list.
- [x] Keep wheeling down: once the row would leave the top edge the highlight
      comes along and rides the **top** edge from then on. Wheel back up and it
      rides the **bottom** edge the same way.
- [x] Wheel down until the last row rests on the bottom edge: scrolling stops
      there (no empty space scrolled in). Keep wheeling: now the **cursor**
      walks on and reaches the very last row. Same at the top.
- [x] After panning, press `j` once: it continues from the highlighted row, not
      from wherever the cursor was before the wheel — pane focus and cursor
      agree.
- [x] Pan, then let a reload happen (or hit the reload key): the view stays
      where it was panned to instead of jumping back to the cursor's old
      position.
- [x] Wheel over a table whose rows all fit in the pane: nothing scrolls, and
      the cursor walks instead of standing still.
- [x] In a **tree** with group headers, pan so the top edge lands on a header
      row: the highlight lands on the first selectable row below it, not on the
      header.
- [x] In a view with **smooth scrolling** (the chat is one): a notch moves
      three _physical lines_, not three rows, so a long message glides rather
      than jumping. Measured on a level with `smooth_scroll: true` and long
      text on: each notch shifts the picture by exactly three screen lines, in
      both directions, and after one of them the top line on screen is the
      continuation of a row whose first line has already left.
- [x] Set `mouse.wheel: cursor` in `tui.yaml`, restart: the wheel walks the
      cursor again like `j`/`k` and the view only follows at the edge.
- [x] Set `mouse.wheel_rows: 1`, restart: one row (one line in the chat) per
      notch, in both modes.
- [x] Still with `mouse.wheel_rows: 1`, press `gg` so the cursor sits on the
      **first** selectable row, then wheel down: the view pans, one row per
      notch, in both directions and across group boundaries. This is where the
      wheel used to look dead, and the cause was not the first row but a **group
      header directly above the cursor**: the pan put that header one line above
      the window, and the rebuild — which shows the header the selection belongs
      to — pulled the offset straight back. Hence both of the old side notes: a
      single `j` moved the cursor off that row and freed it, and `wheel_rows: 3`
      threw the selection far enough out of the window that it was re-entered
      cleanly. A row is now read through the header that belongs to it on both
      sides of the scroll, so a selection whose header has been panned away
      counts as fallen out and the cursor rides down with the view. Measured on
      the grouped trackings list before and after; walking the cursor back up to
      the first row of a group still brings the header on screen, and the
      default three-row notch is unchanged.
- [x] Rebind `common.list_prev` / `list_next` to `k` / `j` alone, with no arrow
      left in the list, and restart: the cursor fallback still works. At the
      edges and in `cursor` mode the wheel presses the **bound** key, not the
      arrow — otherwise the promise above would lapse for every vim-style
      configuration.

Regressions to rule out, because mouse reporting takes things away from the
terminal:

- [x] The wheel still scrolls the focused list, three rows per notch, up and
      down. (Without reporting the terminal turned the wheel into arrow keys;
      the app now has to do that itself.)
- [x] Wheel **sideways** (if the mouse has it): it presses
      `common.column_left` / `column_right`. Those carry no default binding, so
      outside a leaf with `column_cursor: true` nothing moves — and nothing else
      is disturbed either.
- [x] Wheel inside the **editor overlay**, with a buffer longer than the
      overlay: the buffer scrolls and the table behind the overlay stays put.
      There is nothing to pan over an editor, so the wheel falls back to the
      keys — three synthetic `down` presses per notch. The first notches
      therefore only walk the editor's own cursor down the text that is
      already visible; the buffer starts moving once the cursor reaches the
      bottom edge, and comes back the same way. The table behind it never
      moves a line, in either direction.
- [ ] `Shift` + drag still gives the **terminal's own** selection — spanning
      panes, whole rows, its own colours. This is the escape hatch and needs
      no configuration.
- [x] Launch an external editor (`e` on a row) and quit it again: back in the
      TUI, clicking, dragging and the wheel all still work — the editor
      suspend/resume path has to restore mouse reporting along with the
      keyboard protocol. It does because the two travel as one call
      (`suspend_input_modes` / `resume_input_modes`), which is what keeps the
      seven-odd suspend sites from drifting apart. Only an editor that runs
      **in** the TUI's terminal exercises this: a profile that opens its own
      window never suspends anything.
- [x] Run an interactive script and return: same check, same result. Same
      caveat, too — with a `scripts.interactive_command` that launches a
      terminal of its own the TUI keeps the screen and the path is never
      taken.
- [x] Quit the TUI: the terminal is not left in mouse-reporting mode —
      selecting in the shell afterwards behaves normally. Measured from the
      outside, on the terminal's own record of the modes the app asked for:
      while the TUI runs, reporting, button tracking and SGR encoding are all
      on and the alternate screen with them; after the quit key all four are
      off again.

Colours, settings and the off switch:

- [x] Click anywhere once, slowly: **no coloured block** appears under the
      pointer while the button is down, and none is left behind afterwards.
      (This is `mouse.highlight_press`, off by default.)
- [x] Set `mouse.highlight_press: true` in `tui.yaml`, restart: now the cell
      under a press is tinted while the button is down, which shows where a
      drag is anchored. A drag and a double click look the same as before in
      both settings.
- [x] Set `theme.mouse.selection` / `theme.mouse.selection_bg` in the `theme:`
      block of `tui.yaml` (the `tui-theme_<name>.yaml` files are presets),
      restart, select: the highlight uses them. Remove them again and the
      selection falls back to background-on-accent.
- [x] Build without the feature
      (`cargo build --release -p not-yet-done-tui --no-default-features --features clipboard`),
      install and start it: dragging selects the way the terminal always did
      (across the popup border, whole rows), no key or wheel behaviour has
      changed, and a `tui.yaml` that still carries a `theme.mouse:` block — or
      a `mouse.highlight_press` in it — loads without a warning. The pointer
      goes back to the terminal because nothing ever asks for it: the binary
      carries none of the three mode sequences the normal build emits
      (`1000h`, `1002h`, `1006h` — neither build has `1003h`), and the
      terminal's own record of the modes the app switched on stays empty while
      the TUI runs, with only the alternate screen set. Reports that reach it
      anyway are inert — a click, a drag across four rows and three wheel
      notches injected into the running build leave the screen byte for byte
      unchanged, cursor and offset included, and type nothing. Keys are
      untouched in the strict sense: the full binding dump of both builds
      against the same config is identical line for line. A `tui.yaml`
      carrying both the `mouse:` block and a `theme.mouse:` one parses without
      a word of complaint, which is the point of keeping `MouseConfig` and
      `MouseThemeConfig` outside the cargo feature.

## Jira: the linked tickets of an issue (`jira:link`, `o l`)

A child level under `jira:issue`, built like the comment and attachment levels.
A row is the **link**, not the ticket at its other end: `relation` is the phrase
seen from the parent issue's side and the key of the other ticket travels in the
`key` field, which is what lets the ticket-level bindings retarget themselves
with `node_id_from: key` while `d` removes only the link. Jira delivers all
links of an issue in one field and offers no server-side ordering for them, so
the level sorts locally. Prerequisite: the action and the `Links` child are in
the private `views/jira.yaml` (see `docs/examples/views/jira.yaml`); in the
example they sit on a bare `l`, in a which-key setup on `o l`.

- [ ] `o l` on a ticket with links opens the table: one row per link, columns
      Relation / Key / Type / Status / Priority / Assignee / Summary. The
      breadcrumb shows the level, `Esc` goes back to the ticket list.
- [ ] The relation is phrased from **this** ticket's side: on the ticket that
      blocks another one the row says "blocks …", and opening the level on that
      other ticket says "is blocked by …". A wrong orientation would be the
      symptom of the `outwardIssue`/`inwardIssue` inversion being dropped.
- [ ] The Key column names the ticket at the other end (never the parent), and
      Status/Priority/Assignee/Summary describe that same ticket.
- [ ] `o l` on a ticket without links → an empty table with the usual
      empty-level hint, no error banner.
- [ ] `S` sorts by every one of the seven columns, ascending and descending,
      without a JQL banner (the sort is local — nothing goes to the server).
- [ ] `f` (fuzzy filter) matches on key, summary **and** relation phrase.
- [ ] `p` opens the preview: the buffer of the **linked** ticket (body plus
      comments), not an empty pane. An empty pane means the `preview:` block
      lost its `node_id_from: key`.
- [ ] `e` opens the linked ticket in the Markdown editor; save writes back to
      **that** ticket (check its `updated`), not to the parent.
- [ ] `o` (in the example config) opens the linked ticket in the browser.
- [ ] `d` asks "Remove link '<relation>' from <KEY>? The ticket stays. (y/n)".
      On "y" the row disappears after the reload; the linked **ticket** still
      exists (look it up in the ticket list) and the link is gone on its side
      too. On "n" nothing happens.
- [ ] The bookmarks subtab (`m`) has the same level with the same bindings.
- [ ] Headless: `nyd adapter jira <KEY> ls --type jira:link` lists the same
      rows, and `nyd adapter jira <KEY>/link/<ID> show` resolves the composite
      id. Note: `nyd adapter jira:issue:link <KEY> ls` does **not** work — the
      `ls` path ignores the child-type segment and always lists comments (a
      pre-existing quirk, not specific to this level).
- [ ] Anon mode: keys, summaries and assignees appear replaced, the relation
      phrases (Jira-defined, e.g. "relates to") verbatim.

## Jira: linked tickets back into the ticket list (`apply_query`, `o a` / `o t`)

Two `type: apply_query` actions on the link level. They read the `key` cell off
the rows, render it into JQL and show the result in the **tickets** list — which
is what gets the ticket level's own bindings (edit, transition, `c c`, `S`,
preview) back for a linked ticket. `o a` takes every link of the issue, `o t`
only the row under the cursor. Prerequisite: both actions are in the private
`views/jira.yaml` (the repo example binds them to `A` / `t` on the link level).

- [ ] On a ticket with several links: `o l`, then `o a` → the pane is back at
      the tickets level (breadcrumb gone), showing exactly the linked tickets
      and nothing else. The query line reads
      `issuekey in ("KEY-1", "KEY-2", …) ORDER BY updated DESC`.
- [ ] Those rows are ordinary tickets: `e e` edits, `a t` transitions, `p`
      previews, `c c` and `S` work — the level is the ticket level, not a
      leftover child level.
- [ ] `o l`, cursor on one link, `o t` → the tickets list holds that **one**
      ticket (query `issuekey = "KEY-n"`) — the linked one, not the parent.
- [ ] After either: `q` (the query menu) picks a saved query again and the list
      returns to it — the applied query is an ordinary active query, not a mode.
- [ ] Fuzzy-filter the link level first (`f f`, e.g. by a project prefix), then
      `o a`: only the **visible** rows are in the query. This is by design (the
      level's rows are what it reads), so it is a check on the filter, not a bug.
- [ ] `o a` on a ticket **without** links → the notification says nothing was
      found on this level, and the list stays where it is.
- [ ] From the **bookmarks** subtab's link level the two keys are not bound (it
      has no query of its own). If you do bind them there, the action reports
      "this list takes no query" rather than silently listing the bookmarks.
- [ ] The jump really re-lists: the rows are the query's result from Jira, not
      the pane's previous ticket list. (It is a soft load like any other, so a
      repeated `o a` may come from the cache — `r` forces a fresh fetch.)
- [ ] Page the ticket list forward first (a `>`/next-page step), then `o l` and
      `o a`: the result starts at page 1 instead of asking for rows past the end
      of a much shorter list.

## HTML preview on `o p` — one engine, one profile per adapter (Jira + Taiga)

The preview script was split: the whole pipeline (export the workspace, build
the HTML with pandoc, place the window) lives once in
`~/.local/share/not_yet_done/scripts/_lib/nyd_html_preview.py`, and each entry
point is a three-line wrapper that names a **profile**. `_lib` is a sibling of
the `<tab>/<node_type>` folders, not a tab: script discovery only reads the one
directory a level maps to, so it is never enumerated.

Mail is not a profile of this engine. A message has no workspace and no
Markdown, and its page follows the cursor — it has its own renderer,
`_lib/nyd_mail_preview.py`, tested under "Mail: the message under the cursor in
the browser".

The profiles differ where the two trackers do:

|                                    | `jira`                                                      | `taiga`                                                                 |
| ---------------------------------- | ----------------------------------------------------------- | ----------------------------------------------------------------------- |
| Markdown source                    | wiki markup converted by the adapter                        | already Markdown                                                        |
| Jira icon filter (`(-)`, `(/)`, …) | on                                                          | off — those glyphs are literal text                                     |
| `#### CACHE` block                 | stripped                                                    | does not exist                                                          |
| Staleness check                    | remote `updated` vs. mtime, old file kept as `.bak-<stamp>` | none — always re-export                                                 |
| Node id vs. workspace key          | both the key (`KEY`)                                        | id is `task:123`, key comes from the `ref` cell (`proj#42` → `proj-42`) |

Taiga always re-exports because its `ticket.md` is a pure snapshot: no editor
writes back to it, so there is nothing to lose and no cheap way to ask Taiga
for a change stamp without a query body.

Prerequisites: the `o p` shortcut rows in `nyd.db` (`script:jira/jira:issue`
and `script:taiga/taiga:item`, both named `html_preview.py`), and the TUI
restarted after inserting one — script shortcuts are cached per scope.

- [ ] Jira `o p` on a ticket still opens the preview as before: icons rendered,
      no `#### CACHE` block, window title `pandoc-preview/nyd-jira: <KEY>`.
- [ ] Jira `o x p` still opens the **dev** ticket's preview; on a ticket with
      no `dev_ticket` cell it fails with "no dev_ticket set" and no window.
- [ ] Taiga `o p` on an item opens a window titled
      `pandoc-preview/nyd-taiga: <project>-<ref>`.
- [ ] The document shows two header tables (subject/status/assignee/tags and
      ref/type/creator/modified), then the description, then the comments under
      `### @author <when>`. No `===` markers and no completions block — those
      belong to the edit template, not to a document.
- [ ] Every run re-exports: change the subject in Taiga, hit `o p` again, the
      new subject is there without any manual refresh.
- [ ] An item with attachments: the folder
      `<data>/not_yet_done/taiga/<inst>/tickets/<key>-<slug>/attachments/`
      holds the files, and the document ends in an `## Attachments` section —
      images embedded, other files as links. A name with spaces must still be a
      working link (the target is wrapped in `<…>`); a bare `](path with
spaces)` would render as literal text.
- [ ] An attachment the description already embeds appears **once** — inline,
      not a second time in the attachment list.
- [ ] Replace an attachment in Taiga under the same name, run `o p` again: the
      new file is fetched (the sidecar compares the modification stamp, not
      just the file's existence).
- [ ] An item without comments has no `## Comments` heading; one without
      attachments no `## Attachments` heading.
- [ ] `ticket_workspace:` in `views/taiga-adapter.yaml` redirects the folder
      (`~` expanded); unset it falls back to
      `<data-local>/not_yet_done/taiga/<instance>/tickets`.
- [ ] Headless: `nyd adapter taiga:item <id> export_workspace` prints
      "<ref>: exported workspace to <dir>" — the marker the script parses. With
      `--field dir=/tmp/x` it writes there instead.
- [ ] The width picker at the top of the page works in both profiles and the
      choice survives a reload (localStorage).

## Highlighting rows, columns and cells (`highlights:`)

Colour that belongs to the view rather than to the theme. The tests walk the
two producers — the declarative rules and the `load`-hook script — and then the
four surfaces they paint on. Spec:
[`generic-view-spec.md`](generic-view-spec.md#highlights--painting-rows-columns-and-cells).

Preparation — in a view file with a level that has a `status`-like text column
and a numeric one:

```yaml
styles:
  over-budget:
    fg: "#ffffff"
    bg: "#7a1c1c"
    modifiers: [bold]
    selected: { bg: "#a52222" }
  muted: { fg: "#6c6c6c" }

views:
  - name: tickets
    highlights:
      - columns: [<numeric column>]
        style: { bg: "#1c2430", selected: { bg: "#2c3a50" } }
      - when: { field: <status column>, matches: "^(Blocked|On Hold)$" }
        style: over-budget
      - columns: [<status column>]
        when: { field: <status column>, matches: "(?i)^done$" }
        style: muted
```

### The style grammar (phase 1)

- [ ] The three style forms all load: a name (`style: over-budget`), an inline
      map (`style: { fg: "#ff5555" }`) and a bare modifier list
      (`style: [bold, italic]` — font change only, colours untouched).
- [ ] A `styles:` entry of the **view file** shadows one of the same name in
      `tui-theme.yaml`; removing it again falls back to the theme's.
- [ ] `fg: accent` (a theme role) still works next to hex; a bare `abc123`
      without `#` is treated as a role name, not found, and reported.
- [ ] `fg: auto` on a dark `bg` yields the light candidate and on a light `bg`
      the dark one; changing `auto_fg_light`/`auto_fg_dark` in
      `tui-theme.yaml` changes which colour appears.
- [ ] `fg: auto` with a `selected: { bg: … }` of a very different lightness:
      the cursor row picks the **other** candidate — the text stays legible
      when the cursor arrives.
- [ ] `fg: auto` in a style with no `bg` anywhere: nothing is repainted, the
      layer underneath keeps its foreground (no black-on-black).
- [ ] `bg: auto` is reported as ignored; `selected:` inside `selected:` and
      `modes:` inside `selected:` likewise — each a warning, the file still
      loads.

### The rules (phases 2–4)

- [ ] The column rule paints the numeric column in **every** row, and its
      `selected:` background shows while the cursor is on such a row.
- [ ] The row rule paints whole rows whose status matches, background and bold
      included; the row loses its colour again after the status changes and the
      view reloads.
- [ ] The cell rule paints only that one cell in matching rows — the rest of
      the row keeps its normal colours.
- [ ] Precedence: on a row that matches both the row rule and the cell rule,
      the cell wins in the cell and the row colour stands everywhere else.
- [ ] The cursor row keeps the highlight's **foreground and modifiers**; only
      the background falls back to the normal `RowSelected` when the rule set
      no `selected.bg`.
- [ ] Two rules that set different fields (one only `fg`, the other only `bg`)
      combine on the same row; two that set the same field: the **later** one
      in file order wins.
- [ ] `when:` in the list form works for numbers/dates
      (`when: [<numeric column>, ">", 5]`), which the short form cannot express.
- [ ] `when:` in the full form with `and:`/`or:` fires as written.
- [ ] The regex is matched against the **raw** value: a `kind: duration` column
      matches `5400`, not the rendered `1h 30m`; a narrowed column still
      matches on its full value, not on the truncated text with `…`.
- [ ] Case: `matches: "^done$"` does **not** hit `Done`; `'(?i)^done$'` does.
- [ ] A regex written double-quoted with a backslash (`"\d+"`) is a YAML error
      at load; single-quoted (`'\d+'`) it works.
- [ ] A rule with an unresolvable style name, and one with an invalid regex:
      each reported with its level path (`tickets > … .highlights[N]`), each
      inert, and every **other** rule of the file still paints.
- [ ] A rule naming a column the level does not have: reported. A rule naming a
      column that is currently hidden via `c c`: no message, nothing painted;
      unhiding it makes the colour appear.
- [ ] Highlights on a column value produced by a **custom column** or by a
      `load`-hook `cells` patch fire — by then both are ordinary fields.
- [ ] `matches` written into a saved query against the task DB fails loudly
      ("operator not supported in SQL filters") instead of matching nothing.

### The script channel (phase 5)

Preparation — a `background`-mode script bound with `ctrl+h` → `load`:

```python
#!/usr/bin/env python3
# scope: table
# mode: background
import json, os, sys
payload = json.load(open(sys.argv[1]))
out = {row["id"]: {"<numeric column>": {"bg": "#7a1c1c", "fg": "auto"}}
       for row in payload["rows"][:3]}
with open(os.environ["NYD_OUTPUT_FILE"], "w") as f:
    json.dump({"highlights": out}, f)
```

- [ ] The first three rows show the script's background on that column, on the
      **first** frame after `r` — no flicker from unpainted to painted.
- [ ] `"*"` in the column axis (`{"<id>": {"*": {…}}}`) paints the whole row;
      `"*"` in the row axis (`{"*": {"<col>": {…}}}`) the whole column;
      `{"*": {"*": {…}}}` the whole table.
- [ ] Specificity: a table-wide `*`/`*` plus a row-specific entry — the
      specific one wins on its row, the wide one everywhere else.
- [ ] A script style **wins over** a YAML rule on the same address, still per
      field: a rule setting only `fg` and a script setting only `bg` combine.
- [ ] The script may answer with a **name** from `styles:` instead of an
      object (`{"<id>": {"<col>": "over-budget"}}`).
- [ ] An unresolvable style in the answer: one warning naming
      `highlights['<id>']['<col>']`, every other entry still painted.
- [ ] A row id that is not in this load: "… highlighted row id(s) not in this
      load — ignored", the rest painted.
- [ ] `"highlights": []` (wrong shape): one error message, the load survives
      and the rows appear unpainted.
- [ ] Two scripts bound to `load` on the same level: they fold in name order,
      the alphabetically last one winning per (row, column).
- [ ] Bind the same script to **`reload`** instead: "Script output has
      `highlights` — ignored (only a `load` hook paints rows)", nothing is
      painted. Running it by hand from the menu says the same.
- [ ] A script answering with nothing but `highlights` on a `reload` hook gets
      **one** message, not additionally "missing `commands` array".
- [ ] Staleness: edit a value the script colours from, without reloading — the
      colour stays as it was until the next load. (Expected, documented.)
- [ ] A ramp script (colour computed per row from a ratio) produces a visibly
      graded column, and `fg: auto` keeps every step legible from end to end.

### The surfaces (phase 6)

- [ ] **Table** — as tested above.
- [ ] **Card** (`card:` on the level): a rule without `columns:` paints the
      whole card; with `columns: [x]` only the **value** of that field, its
      label keeping the card's own label style.
- [ ] **Details** (`o`, the record-detail split): the rules of the **source**
      level fire against the record on show; a rule with `columns: [x]` paints
      the value cell of row `x` in the split.
- [ ] A value in the split that **wraps** over several lines carries the colour
      on all of them, not only the first.
- [ ] Moving the cursor in the source pane repaints the split for the new
      record.
- [ ] **Tree**: a row wears its **own** level's rules — a rule on the parent
      level does not colour the children, and vice versa (highlights are not
      inherited, unlike `columns:`).
- [ ] Two tree levels with different rules, both expanded: each row is painted
      by its own level, with no colour bleeding between them.
- [ ] A cell rule in tree mode whose column the level does not render paints
      nothing; on `tree_label` the pre-styled segments may swallow it — the row
      form works there.
- [ ] `modes: [table]` on a rule: painted in the table, not on the card and not
      in the split. `modes: [card, details]` the other way round.
- [ ] `modes:` on the **style** alone restricts it the same way; a rule with
      its own `modes:` **replaces** the style's list rather than intersecting
      (style `[table]` + rule `[card]` paints on the card).
- [ ] The same named style used by two rules of different reach behaves
      differently per rule — no duplicate style needed.

## Repeating a request that produced no answer (`retry:` in every adapter)

Jira, Confluence, Kimai, Taiga and Stoat all send their requests through the
same seam (`not-yet-done-content/src/http_send.rs`). A transport failure — the
connection refused, reset or timed out — is repeated as far as the adapter's
`retry:` block and the HTTP method allow; an HTTP status, even 5xx, is never
repeated. Test one adapter thoroughly and the rest by spot check.

- [ ] **A brief outage heals silently:** cut the connection to the instance
      (block the tunnel/network), trigger a listing, restore the connection
      within the backoff → the list appears without an error banner.
- [ ] **A lasting outage still ends in a clean error:** leave the connection
      cut → after the attempts are used up a normal error message appears, no
      hang. With `attempts: 4` the wait is visibly longer than with the
      default 2.
- [ ] **`attempts: 1` switches repeating off:** the first failure is the error.
- [ ] **The log names the repeat:** with `NYD_DEBUG=1`, the log file carries a
      `RETRY <METHOD> <url>: attempt 1 of 2 failed: …` line before the second
      request, and the failure line names the _cause_ ("connection refused"),
      not just "error sending request".
- [ ] **A write is not doubled after a timeout:** with a very short
      `request_timeout_secs` (e.g. 3) against a healthy but slow instance,
      post a comment / transition an issue → it lands **once**. Check the
      instance: no duplicate comment, no double transition.
- [ ] **A write is repeated when nothing reached the server:** stop the
      instance (or block it before the handshake), post a comment, bring it
      back within the backoff → the comment lands once, no error.
- [ ] **A read is repeated even as a POST:** the Jira search (`POST
/rest/api/2/search`) survives a dropped connection — the very case
      "error sending request for url …" came from.
- [ ] **An unknown field in the block is rejected:** `retry:` with
      `attemps: 3` (typo) makes the adapter fail to load with a config error
      naming the field, rather than being silently ignored.
- [ ] **An absent block means the default:** an adapter YAML without `retry:`
      behaves as before (2 attempts, 250 ms).
- [ ] **Attachments are unaffected:** uploading an attachment (Taiga, Stoat)
      still works; its multipart body cannot be repeated and is sent once —
      the timeout still bounds it.

## Taiga: comments by somebody else in the `e e` buffer (`[not yours]`)

Taiga only lets a comment's **author** edit it — a foreign edit is answered
with `403 PermissionDenied` on `…/history/<type>/<id>/edit_comment`, while the
item PATCH of the same save still goes through. The buffer therefore marks
those comments and the adapter refuses the edit before a request goes out.
Deletion stays open, because Taiga also lets project admins delete a foreign
comment.

Points 1, 3 and 5 are confirmed headless: `EDITOR` is pointed at a script that
prints the prepared buffer and exits non-zero, so the CLI aborts before it
executes, and the edited buffer is fed back with
`adapter taiga <type>:<id> edit_with_comments --file <buf>`. A refusal sends no
request, and an unchanged header sends no PATCH, so the run touches nothing.

- [x] `e e` on a ticket that carries comments from two people: the header line
      of every comment written by somebody else reads
      `--- @author <ts> [not yours] (id=…) ---`, own comments are unmarked.
- [ ] Change nothing, `:wq` → no `edit_comment` request at all (with
      `NYD_DEBUG=1` the log shows none), the notification reports no comment
      operations.
- [x] Change a **foreign** comment, `:wq` → the item changes land and the
      message names the refusal locally: `edit <id>: not authored by you — …`.
      No 403 in the log, because no request was sent.
- [x] Change **only** a foreign comment and nothing else → the refusal is still
      reported (`unchanged (errors: edit <id>: …)`). A refusal is news even when
      no write happened; answering `no changes` would read as an empty buffer.
- [ ] Change an **own** comment → it is updated as before, `comments: ~1`.
- [x] An editor that strips trailing whitespace on save (`:%s/\s\+$//` before
      `:wq`, or an autocmd doing it) → no comment is counted as changed, no
      request, no refusal. This is the case that produced the 403 without
      anybody touching a comment.
- [ ] Indentation and blank lines still count: add a blank line inside an own
      comment, or indent a line by four spaces → the comment is updated.
- [ ] Delete the ` [not yours]` marker by hand and edit the body → still
      refused locally: ownership is read from the buffer as it was rendered,
      not from what the user typed.
- [ ] `del` as the sole line of a foreign comment → the request goes to Taiga:
      as a project admin it is deleted, otherwise the server's 403 appears in
      the message.

## Taiga: every header field in `clone`, `e`/`edit_full` and `e e`

The editable header of the Taiga buffer lists every field the item type has,
in `clone` as well as in both edit buffers: `status`, `assignee`, `tags`,
`watchers`, `blocked`, `blocked_note`, plus per type `sprint`, `points`,
`epics`, `due_date`, `client_requirement`, `team_requirement` (user story),
`user_story`, `iocaine` (task), `issue_type`, `priority`, `severity` (issue).
Lines may come in any order; a key given twice is an error. The completions
at the end of the buffer list the allowed sprints, roles, points, issue types,
priorities and severities.

Checked headless on a throwaway story that was deleted afterwards: `EDITOR`
points at a script that copies the buffer and exits non-zero, the edited
buffer goes back with `adapter taiga <type>:<id> clone -m …` or
`… edit_with_comments -m …`.

- [x] `clone` of a story: the header lists every story field, subject and tags
      from the source, the rest empty; the header comment says that empty
      fields keep Taiga's defaults.
- [x] `clone` with the lines shuffled and `status`, `assignee`, `watchers`,
      `points: rr_ux=3, rr_back=5`, `due_date`, `blocked: yes`,
      `blocked_note`, `team_requirement: yes` set → the new story carries all
      of them, `@uu_<user>` in the description became `@<username>`.
- [x] `clone` with invalid values (unknown status, user, sprint or point,
      `due_date: 31.03.2026`, `blocked: maybe`) → the buffer comes back with
      one error per field, nothing is created.
- [x] `e e`, header lines in reverse order, several fields changed at once
      (`points`, `client_requirement`, `team_requirement`, `due_date`,
      `watchers`) → every change lands, the other fields keep their values.
- [x] `e`/`edit_full` on an unchanged buffer → `no changes`.
- [ ] `due_date:` emptied, `blocked: no` → date removed, block lifted.
- [ ] Two `status:` lines → `line N: duplicate field `status``, nothing sent.
- [ ] Story: `epics: <ref>` added and later removed → the story is linked to
      the epic and unlinked again; the buffer shows `<ref>  # <subject>`.
- [ ] Task: `user_story: <ref>` moves the task, an empty `user_story:` in
      `clone` creates it without a parent story.
- [ ] Issue: `issue_type`, `priority`, `severity` change; emptying one of them
      in an edit is refused (`issue_type must not be empty`).
- [ ] Project with sprints: `sprint: sp_<name>` sets the sprint, empty removes
      it.
- [x] Removing yourself from `watchers` does not stick: Taiga keeps the
      saving user (who was also mentioned in the description) as watcher.
      Another watcher written into the line is added.

## A credential slot that may ask (`type: script`)

A provider slot that has no `auth:` block behind it — a calendar connection's
`password:`, an SSH hop's — can still run the credential script that speaks the
round protocol, and its form is put in front of the user over the adapter's
prompt stream. So a locked password store asks _inside_ the TUI instead of
letting `gpg` open a `pinentry` window the frontend knows nothing about.

Arrange the two states with the agent, not with the config: `gpg-connect-agent
reloadagent /bye` drops the cached passphrase (locked), any successful decrypt
warms it again (unlocked). `pgrep -a pinentry` while a dialog is up is the
check that nothing opened behind the TUI.

- [ ] **Warm agent**: open the tab whose connections use the script → the rows
      arrive with no dialog at all. The script is still run; it just has
      nothing to ask.
- [ ] **Locked agent**: reload the agent, then reconnect → the TUI's own
      credential form appears, titled by the script's `header`, the passphrase
      field masked. `pgrep -a pinentry` finds nothing.
- [ ] Answer it correctly → the connection completes and the following
      connections come up silently (the agent is warm now).
- [ ] **Wrong passphrase** → the same form comes back, this time with the
      script's `error` line above it. Answering correctly on the retry still
      completes.
- [ ] Keep answering wrong → after the round cap the connection fails with
      `still asked for input after 5 rounds`, and the TUI stays usable.
- [ ] **Dismiss** the form (`esc`) → the connection reports the credential as
      unavailable and names the script. No hang, no second dialog, the tab can
      be reloaded to try again.
- [ ] **Several slots, one script**: with a cold agent, reconnect a tab whose
      connections all read from the same script → **one** dialog, not one per
      connection; the others wait for it and then resolve.
- [ ] **No listener** (CLI): with a warm agent `adapter <inst> ls` works as
      before. With a cold one it fails loudly — the message names the script
      and says there is no interactive frontend — instead of hanging or
      opening a `pinentry` window in a headless run.
- [ ] A script that returns **several** values into a slot without `field:` →
      the error names the keys it got and asks for `field:`. Adding
      `field: <key>` resolves it.

## Per-adapter auto reload (`adapter.auto_reload`)

Set on the Jira instance as `auto_reload: 10m`. For a quicker round use
`auto_reload: 30s` while testing and put it back afterwards.

- [ ] **It fires**: open Jira, let it load, note the top row, change a ticket
      in the browser so the order or a cell must change, wait out the
      interval → the table refreshes by itself; the load banner appears
      briefly, the selected row is kept.
- [ ] **It refreshes, it does not connect**: restart the TUI and do _not_
      open the Jira tab. After more than one interval nothing has been
      fetched — no credential dialog, no banner on the tab bar. Only after
      the first `r` does the timer start running.
- [ ] **A manual reload resets the clock**: press `r` shortly before the
      interval runs out → the automatic reload does not come right after it,
      but a full interval later.
- [ ] **Drilled in**: drill into a ticket's comments and wait out the
      interval → the _comment_ level reloads, the pane does not jump back to
      the ticket list.
- [ ] **A background tab too**: switch to another tab, wait out the
      interval, switch back → the data is fresh (the fetch ran without the
      tab being visible), no dialog stole the focus meanwhile.
- [ ] **No auto reload configured** (any other tab): sits there unchanged
      for as long as you like; only `r` fetches, and its tab bar entry
      carries no interval.
- [ ] **The bar says so**: the Jira entry reads `3 Jira (10m)` — already
      before the tab has ever loaded, and unchanged while a load runs.
      `tabs.auto_reload_hint: false` in `tui.yaml` removes it from every tab
      and the bar keeps its layout (no second line appearing).
- [ ] **Bad interval**: write `auto_reload: 10` (no unit) into the view file
      and save it from `:config` → the write is rejected with
      `view-config parse: … has no unit (expected s/m/h/d)` and the editor
      reopens on it. `10m` saves again. Beware: a bad view file that reaches
      disk any other way is skipped silently by instance discovery — the tab
      is simply gone, and the CLI then only says it knows no such instance.
- [x] The CLI ignores it: `nyd adapter jira help --full` prints the level with
      `auto_reload: 10m` set (checked headless, 2026-08-31); a real
      `nyd adapter jira ls -q '<JQL>'` still runs one request and exits.

## Mail (IMAP): the folder tree and its messages, one account per subtab (phases 0-2a)

Prerequisite: copy
[`docs/examples/views/mail-adapter.yaml`](examples/views/mail-adapter.yaml) and
[`docs/examples/views/mail.yaml`](examples/views/mail.yaml) into
`~/.config/not_yet_done/views/`, replace the example accounts with real ones
(ids may stay `work`/`bridged`/`club` — the view's `query:` lines name them),
and add `Mail` to `tabs.order` in `tui.yaml`. Message BODIES do not exist yet:
this block ends at the envelope rows — no preview pane, no attachments.

### Headless (no TUI needed)

- [ ] **The type is registered**: `nyd config auth mail` prints the mechanisms
      `password` (fields `username`, `password`) and `xoauth2` (`username`,
      `token`) with their providers. This works before any account exists —
      it reads the mechanism table, not the config.
- [ ] **The instance is found**: `nyd adapter` lists `mail (type: mail)`. If
      it does not, the view file was rejected — instance discovery skips a bad
      view file silently, so start the TUI, which reports the parse error, and
      the CLI otherwise only says it knows no such instance.
- [ ] **The levels document themselves**: `nyd adapter mail help --full` names
      the root and its children (`Account` / `Folder`), and the folder level
      lists the columns `name`, `unread_count`, `total`, `path`. No login
      happens. KNOWN GAP: `nyd adapter mail:folder help` still reports a leaf
      level — the message children are built from a folder's id, and the
      type-level probe has none, so the CLI cannot document the level yet.
      The TUI reaches it normally.
- [ ] **Accounts without the network**: `nyd adapter mail ls --type mail:account`
      prints one row per configured account (name, address, host, id) —
      immediately, with no credential prompt. This is config, not IMAP.
- [ ] **The folder tree headlessly** (phase 1's own definition of done):
      `nyd adapter mail ls --type mail:folder -q 'account:work'` asks for the
      password once and prints the top-level folders with their unread/total
      counts, `INBOX` first.
- [ ] **A scope that names nobody**: `-q 'account:nope'` is refused with a
      message naming the ids the instance actually holds — it does not fall
      back to the first account.
- [ ] **A term nobody understands**: `-q 'is:unread account:work'` is refused
      and says what a folder query understands. A silently dropped term would
      look exactly like a filter that matches everything.
- [ ] **No scope, several accounts**: `nyd adapter mail ls --type mail:folder`
      refuses and names the `account:<id>` syntax. With a single-account
      instance the same call simply works.

### In the TUI

- [ ] **One tab, many mailboxes**: the Mail tab opens on `Work`; `b` and `a`
      switch to the other subtabs. Each shows _its own_ folders — the surest
      check is a folder name that exists in only one of the accounts.
- [ ] **Only what you look at connects**: start the TUI, open Mail, stay on
      `Work`. Only the Work account asks for its password; the other accounts
      are never contacted. Switching to `Bridged` connects that one, and now.
- [ ] **The prompt says whose password it wants**: the credential dialog's
      header carries the account label (`Work: …`). With three mailboxes
      behind one instance, an unlabelled "Password:" is unanswerable.
- [ ] **Counts**: `INBOX` shows plausible unread/total numbers — compare
      against Thunderbird on the same account. `Total` is the message count,
      not the size.
- [ ] **A container has no counts**: a `\Noselect` folder (one that only holds
      subfolders, e.g. `Archive` above `Archive/2019`) shows _empty_ count
      cells, not `0`.
- [ ] **Names are decoded, paths are not**: a folder with a non-ASCII name
      reads correctly (`Entwürfe`, not `Entw&APw-rfe`). Switch the `path`
      column on via `c c` → it shows the server's own spelling, which is what
      `exclude_folders:` matches and what a bug report should quote.
- [ ] **Expanding is free**: expand and collapse a folder with subfolders
      several times → instant, no load banner. The hierarchy came with the one
      `LIST` at the top level; only `r` re-lists.
- [ ] **Reload**: create a folder in Thunderbird, press `r` → it appears.
      Without `r` it does not (phase 6 brings `IDLE`).
- [ ] **Excluding**: add `exclude_folders: ["Trash*"]` to an account, reload
      the config, press `r` → `Trash` and everything below it are gone from
      the tree, the rest is unchanged.
- [ ] **A subtree subtab**: the `Club archive` subtab (`query: "account:club
folder:Archive"`) opens _inside_ that folder — its top row is the first
      child of `Archive`, not `INBOX`.
- [ ] **Unread emphasis**: a folder holding unread mail carries the marker and
      the `unread` colour; the tab bar prefixes `Mail` with `✉` while any
      subtab has unread. Reading the mail elsewhere and pressing `r` clears
      both.
- [ ] **A wrong password heals**: answer the prompt wrongly → a clear error,
      no crash, the tab stays usable; `r` asks again and the correct password
      connects (no restart needed).
- [ ] **A server that is not there**: point an account at a host that does not
      answer → the banner says what it is doing and for how long, the request
      is repeated per `retry:`, and the failure names the account. The other
      subtabs keep working.
- [ ] **Transport**: an account with `security: starttls` on 143 and one with
      `security: none` against a local bridge both connect. Neither is guessed
      from the port.

### Messages under a folder (phase 2a)

- [ ] **Enter opens a leaf folder's mail**: put the cursor on a folder with no
      subfolders (`INBOX` on most servers) and press Enter → the message list
      opens in a pane beside the tree, newest mail first. The arrow and Enter
      now agree: a row with no arrow no longer swallows the key.
- [ ] **`m` opens any folder's mail**: put the cursor on a folder that _does_
      have subfolders and press Enter → it expands (unchanged). Press `m` →
      its own messages open. `m` on a leaf folder does the same as Enter.
- [ ] **From a nested folder too**: expand `Archive`, put the cursor on
      `Archive/2019`, press `m` → that folder's mail, not `Archive`'s.
- [ ] **The pane is the tree's own**: with the list open, move the cursor to
      another folder and press `m` again → the same pane is REPLACED, no third
      pane stacks up. Closing the tree pane takes the list with it.
- [ ] **The cursor lands on the first unread**: open a folder with unread mail
      → the cursor sits on the oldest unread message, with the rest of the
      unread run below it. With nothing unread it lands on the newest.
- [ ] **A row is an envelope**: flags, sender, subject, date and (via `c c`)
      size, attachment count, recipient. Compare a handful against
      Thunderbird — especially a mail with an encoded subject (umlauts,
      `=?UTF-8?…?=`) and one whose sender has a display name.
- [ ] **A mail with no subject**: shows `(no subject)`, not an empty row you
      cannot aim at.
- [ ] **The flag glyphs**: `●` unread, `↩` answered, `★` flagged, `✎` draft,
      `📎` has an attachment — in that fixed order, so the column does not
      jitter from row to row. An unread mail is also painted in the `unread`
      colour.
- [ ] **Paging is server-side**: in a mailbox with more mail than
      `page_size`, `>` fetches the next window (brief load, the counter in the
      status line moves) and `<` comes back. The total is the mailbox's, not
      the page's.
- [ ] **A big mailbox opens fast**: Gmail's `All Mail` (tens of thousands of
      messages) opens in about the time `INBOX` does — the page is fetched,
      not the mailbox.
- [ ] **Sorting is honest**: `c s` on `from` sorts the rows on screen and the
      status line says the sort applies to the page. Paging on and back does
      not silently re-sort the whole mailbox.
- [ ] **The query is IMAP SEARCH**: with the message list focused, edit the
      query to `UNSEEN` → only unread mail. `FROM <someone>` and
      `SINCE 1-Sep-2026` work the same way. A syntactically wrong search is
      refused by the server with a readable message and the session survives
      (the next key still works, no reconnect).
- [ ] **Nothing is downloaded**: watch a folder of large mails scroll past —
      no delay per row, no growth in the message store. A body is a separate
      fetch, and only pressing `p` makes it.
- [ ] **A restored cursor does not connect**: leave the TUI with the cursor on
      a message, restart → the Mail tab restores without logging in (the row
      resolves from its id alone).

### Reading a message and its files (phase 2b)

- [ ] **`p` opens the body**: with the cursor on a message press `p` → the
      preview pane shows a header block (From, To, Subject, Date, and
      `Attachments:` when there are any), a blank line, then the text.
- [ ] **Reading does not mark read**: pick an unread mail, read it with `p`,
      move away, press `r` → it is STILL unread, here and in Thunderbird. The
      fetch peeks; marking read is phase 5 and deliberate.
- [ ] **HTML-only mail is readable**: a newsletter with no `text/plain` part
      shows as flowing text, not as tag soup and not as an empty pane.
- [ ] **Umlauts survive**: a mail in `quoted-printable` / ISO-8859-1 reads
      correctly — no `=FC`, no mojibake. Compare one against Thunderbird.
- [ ] **The second read is free**: read a mail, move away, read it again → it
      appears at once, with no load banner. Reconnecting (`r` after a dropped
      session) throws the cache away, so the next read fetches again.
- [ ] **The preview is not markdown**: a mail containing `*asterisks*`, `#`
      at the start of a line or `>` quoting shows those characters as written
      — nothing is reflowed or styled away.
- [ ] **Drilling into the files costs nothing**: a mail with `📎` has an arrow;
      opening it lists the attachments instantly, with no round trip (the
      structure rode along with the envelope). Name, type, size and part
      number are filled in.
- [ ] **A mail without files is a leaf**: no arrow, and Enter does not open an
      empty level.
- [ ] **`o` opens one**: put the cursor on an attachment and press `o` → the
      file opens in the desktop's handler, with its real name and its real
      content (a PDF is a PDF, not base64 text). Pressing `o` a second time
      reuses the copy instead of fetching again.
- [ ] **`D` saves them all**: press `D`, answer with a directory (`~` is
      expanded) → every attachment lands there, prefixed by its part number so
      two files of the same name do not collide. The message says how many.
      Aiming `D` at an existing FILE is refused before anything is fetched.
- [ ] **Only the part travels**: opening one attachment of a large mail is
      quick — the part is fetched, not the whole message.
- [ ] **A renumbered mailbox refuses**: with a message open, have the server
      renumber the mailbox (or use a stale restored cursor) → a clear error,
      never a different mail's body.

- [ ] **Real-data sweep**: no real mail domain, address or password anywhere in
      the repo — the examples use `example.org`/`example.net` and the
      credentials come from `pass`.

### Importing from Thunderbird (phase 3)

- [ ] **It finds the right profile**: run `nyd config import-thunderbird
--stdout` with no flags → the accounts printed are the ones Thunderbird
      shows, not an older profile's. On a machine with several profiles, check
      that the one named in `installs.ini` won.
- [ ] **Every IMAP account arrives**: the count matches Thunderbird's account
      list minus Local Folders. Host, port, security and **login name** agree
      per account — compare against Thunderbird's own server settings, which
      are the values known to work.
- [ ] **A login name that is not the address is carried**: an account logging
      in by account name rather than by e-mail keeps that name, and the run
      says so in a note.
- [ ] **The bridged pair keeps two ids**: two mailboxes on the same host and
      port get different ids and different subtabs.
- [ ] **An OAuth2 account is flagged**: the run says the store needs an app
      password for it rather than importing something that cannot log in.
- [ ] **Nothing secret moved**: `grep -i pass` over both generated files finds
      only `pass_credentials.py` invocations and store PATHS — no password,
      and Thunderbird's `logins.json` was never opened.
- [ ] **An existing config is safe**: run it a second time without `--force` →
      it refuses and names the file; the hand-written config is untouched. With
      `--force` it overwrites.
- [ ] **The output actually loads**: point `XDG_CONFIG_HOME` at a scratch
      directory holding the two generated files and start the TUI → the Mail
      tab comes up with one subtab per account, and `nyd adapter mail help
--full` prints the levels without connecting.
- [ ] **The guessed paths are printed**: every account's `<prefix>/<id>/pass`
      appears in the summary, marked as a guess. `--pass-prefix` changes all of
      them.
- [ ] **A POP3 account is named, not dropped**: if the profile has one, it is
      listed under "not imported" with the reason.

### One account's failure stays on its own subtab

Six accounts in one instance, one subtab each. The status used to travel on a
single instance-wide channel, so a `Failed` from the account you looked at for
a moment appeared on every other subtab — and stayed, because that channel
keeps its last value and a subtab that is already loaded publishes nothing new.
Each subtab now subscribes under its own `account:<id>` query.

- [ ] **The failure is where it happened**: switch to an account whose server
      is unreachable (point one at a closed port) → its subtab says
      "connection refused". Switch to a working account → its list is there
      and **no** banner. Switch back and forth: each subtab keeps saying its
      own thing.
- [ ] **A failure that heals disappears**: bring the server back, press `r` on
      the failing subtab → the banner goes and the folders load. The other
      subtabs never showed it and are unchanged.
- [ ] **The login form names the account**: an account whose store must be
      unlocked shows the form with that account's name in the title, not the
      instance's — the scoped channel keeps the label the merged one added.
- [ ] **Still one form at a time**: two accounts that both need to ask do so
      one after the other, never two dialogs at once.
- [ ] **A view over all accounts still works**: the root level (no
      `account:` in its query) shows the account rows and hears every account,
      as before.

### A command that gets no answer (`command_timeout_secs`)

IMAP runs one command at a time on one connection, so a server that neither
answers nor closes does not hold up one request — it holds up the account. That
is what "loading INBOX 50s" looked like, on a mailbox that had opened in
seconds a minute earlier. Every command now runs under a deadline
(`command_timeout_secs`, 60 s by default, per instance or per account, `0` off).

- [ ] **Normal work is untouched**: with the default, opening folders, reading
      mail and saving attachments behave exactly as in the blocks above — a
      deadline that never goes off is invisible.
- [ ] **The banner names the limit**: while a folder loads, the connect/busy
      line says what is running and how long it may take, and counts up
      towards that limit rather than counting alone.
- [ ] **A stuck server costs one command, not the account**: set
      `command_timeout_secs: 5`, then cut the connection mid-request (block
      the port with a firewall rule, or suspend the server) → within about
      five seconds the error reads "no answer in 5s — giving up on this
      connection", the banner closes, and the very next key works again on a
      fresh session. The other subtabs are unaffected.
- [ ] **A deadline is not waited out twice**: the log shows one attempt for
      that command, not a retry — repeating a command that already ran out of
      time only makes the wait twice as long. A session the **server** ended
      (`* BYE`, a dropped socket) is still retried once, silently.
- [ ] **The limit is per account too**: give one slow account its own
      `command_timeout_secs` → only that account's commands run under it; the
      instance value stands for the rest. `0` on either level means no
      deadline at all.

### Refresh reloads the list you are looking at

`r` is a hard reload: the adapter aborts in-flight work and drops caches
before anything is listed. It now targets the level the pane is **showing**,
not the pane's root — in the message list it used to answer with the folder
tree, in the pane that was showing mail.

- [ ] **In the message list**: `r` on a folder's messages re-fetches those
      messages. The folder tree beside it is untouched, and the cursor stays on
      the message it was on.
- [ ] **In the folder tree**: `r` still re-lists the folders, as before.
- [ ] **Everywhere else a pane drills**: a chat's message list, a
      `postgres:table`'s rows, a Jira ticket's links — `r` re-fetches that
      level, never the root.
- [ ] **Auto-reload follows suit**: a tab with `adapter.auto_reload` left
      sitting in a drilled pane refreshes that level when the timer fires,
      instead of silently replacing it with the root listing.

### A connection that is refused (`retry:`)

The other half of "connection refused": a mail server that is restarting, or a
VPN route that comes up a second after the tab did, refuses the socket once and
accepts it right after. Showing that as a failed account makes the user clear
an error that had already passed, so the login is now repeated per `retry:`
(`attempts`, `backoff_ms`; per instance, overridable per account) and the
account is only reported as failed after the last attempt.

- [ ] **A hiccup is invisible**: stop the mail server, open its subtab, start
      the server again within the backoff → the folder tree fills in and no
      `Failed` banner is left behind.
- [ ] **The banner counts the attempts**: while it retries, the connect line
      names the failure and says another attempt is coming, and shows `(2/2)`
      rather than looking like the first try each time.
- [ ] **A server that stays down still fails**: leave it stopped → after
      `attempts` attempts (and not before) the banner reads `Failed` and names
      the account, exactly as before this change.
- [ ] **A wrong password is asked once**: put a wrong password in the store →
      one `LOGIN` reaches the server, the credential dialog opens, and nothing
      is replayed. Repeating a refused login is how an account gets locked.
- [ ] **Cancelling still cancels**: close the credential dialog → the account
      fails immediately, with no further attempt.
- [ ] **`attempts: 1` turns it off**: an account with that setting fails on the
      first refusal, with no wait in between.
- [ ] **Per account**: an account with its own `retry:` uses it; the rest use
      the instance's.

## Mail: the message under the cursor in the browser (`o p` + `row_change`)

Two scripts on the message level: `html_preview.py` on `o p` opens the preview,
`preview_follow.py` on the `row_change` hook keeps it on the row the cursor
rests on. Both are wrappers around `_lib/nyd_mail_preview.py` — the mail
renderer, **not** the pandoc engine the Jira and Taiga previews share. A
message is no workspace item and its body is HTML, so nothing here goes through
Markdown: the adapter's `export_html` writes the message to disk and the script
builds the page itself.

The point of the test is that there is only ever **one** window, that it never
takes the focus away from the TUI, that a hook firing on every row costs
nothing while nobody is watching, and that a mail cannot phone home.

The page keeps itself current: `preview.html` asks for `stamp.js` a few times a
second and reloads when the stamp names another message. Both come from a small
loopback server the first `o p` starts, which makes every poll proof that
somebody is still looking. That heartbeat is what the follow decision reads —
asking the window manager for a title cannot work, because a title belongs to
the window's active tab and a preview sitting behind another tab then looks
closed.

Both are bound in `nyd.db` (`query_shortcut` / `script_hook`, scope
`script:mail/mail:folder/mail:message`), and the message level carries a
`type: script` action (`x`) — without one there is no script scope at that
level, so neither the shortcut nor the hook exists. The TUI caches its
shortcuts, so a **restart** is part of the preparation.

- [ ] **`o p` opens it**: on a message row a qutebrowser window comes up
      **beside the TUI** (see the placement block below), titled
      `pandoc-preview/nyd-mail: <subject>`, with the subject as the heading and
      From/To/Cc/Date as a field block above the message; attachment names are
      listed when there are any.
- [ ] **An HTML mail looks like the mail**: a newsletter or a reply from a web
      client keeps its headings, emphasis, lists, tables and link colours — no
      raw `<td>` markup in the text and no wall of unstyled lines. A link opens
      in a new window.
- [ ] **The sender's own images are there**: a mail carrying its logo or a
      screenshot as an inline (`cid:`) part shows it, and the page is a single
      file — those parts are embedded, not linked.
- [ ] **Remote images stay off**: a mail pulling images off a server shows
      placeholders and a bar saying how many were blocked and why. Press **Load
      images** → they appear. Before that click nothing is fetched (the
      browser's network log, or simply working offline, is the proof).
      `NYD_MAIL_REMOTE_IMAGES=1` loads them from the start.
- [ ] **Nothing in the mail runs**: an HTML mail carrying a `<script>`, an
      `onclick=`, a `<style>` block, an `<iframe>` or a form renders as text and
      layout only — no dialog, no request, no page of the sender's design.
- [ ] **A mail written in Word is not an empty box**: a message from Outlook or
      Word (`<meta name=Generator content="Microsoft Word …">`, two `<meta>`
      tags and a conditional comment in the head) shows its text. Those tags
      never close: a renderer that counts one as the start of a region to skip
      swallows the whole message and leaves a header card above a blank frame.
- [ ] **A body that cannot be shown falls back**: when the markup sanitises
      away to nothing, the text part is rendered instead — never an empty box.
      The worker log says so (`the html part sanitised to nothing`), because
      that is a fault of the renderer, not of the mail.
- [ ] **A plain-text mail reads like mail**: single line breaks stay breaks, a
      quoted passage is coloured as a quote and the reply typed under it is
      **not** part of it, a bare URL is a link — and `*asterisks*`, `#hash` and
      `_underscores_` stay exactly as typed. This is no longer Markdown.
- [ ] **The focus stays in the terminal**: the new window appears, the cursor
      keeps moving in the table without a click.
- [ ] **The cursor pulls the page along**: `j` to the next message → after the
      settle delay the page shows that message, in the same window, without a
      flash of white.
- [ ] **Fast is quiet**: hold `j` over a dozen rows → only the row you come to
      rest on is rendered (the preview never walks the whole path).
- [ ] **A second `o p` opens no second window**: press it again on another row
      → the page that is open reloads, the window count stays at one.
- [ ] **A folder row does nothing**: the hook is bound on the message level, so
      moving in the folder tree leaves the preview where it was.
- [ ] **A preview in a background tab still follows**: put the preview into a
      tab of a window whose other tab is in front, or on another workspace
      → the page still updates. Whether somebody is looking is decided by the
      page's own heartbeat, not by a window title: a title belongs to the
      window's **active** tab, so asking Sway for one left every background
      tab looking closed.
- [ ] **Closing the window ends it**: close the preview, move the cursor over
      several messages → within seconds (a heartbeat counts as stale once it
      is older than four poll intervals) nothing is rendered any more and no
      notification appears. `<preview dir>/follow.log` names the decision and
      the age of the heartbeat for every run. Re-open with `o p`.
- [ ] **A page that is still starting is not cut off**: `o p`, then move the
      cursor at once, before the browser has fetched anything → the page
      follows. `NYD_PREVIEW_FOLLOW_GRACE_S` (30 s) covers exactly the gap
      between opening a window and its first heartbeat; wait longer than that
      without a browser and the following stops.
- [ ] **A message read twice costs no login**: go back to a message you have
      already previewed → the page is back at once, from
      `~/.local/share/not_yet_done/mail/<instance>/preview/pages.v<N>/<key>.html`,
      with no CLI call and no touch of the account. A body cannot change under
      its uid, so the cache is not a guess — `NYD_MAIL_PREVIEW_REFRESH=1`
      renders again anyway.
- [ ] **A fixed renderer does not serve old pages**: the cache directory
      carries the renderer's version, so raising `RENDER_VERSION` renders every
      message again and the previous directory is removed on the first render.
      Without that, a page built by a broken renderer would outlive the fix.
- [ ] **The settle delay is the one from the config**:
      `script.row_change_delay_ms: 1000` in `tui.yaml`, restart → the preview
      visibly waits a second after the cursor stops.
- [ ] **The poll interval is a knob**: `NYD_PREVIEW_POLL_MS=250` follows more
      eagerly; `NYD_PREVIEW_POLL_MS=0` takes the poller out of the page, and
      then `o p` opens a window per invocation and the hook stops rendering —
      a page that cannot reload is not one to write into.
- [ ] **It survives a dead browser**: kill qutebrowser, move the cursor → the
      hook returns silently; `o p` opens a fresh window.
- [ ] **The preview is served, and only to this machine**: the page comes from
      a loopback server, `http://127.0.0.1:<port>/<token>/preview.html`, whose
      port and random token are noted in `<preview dir>/server.json`. Without
      the token, with a wrong one, or with a `../` in the path the answer is
      404 — the server hands out the preview directory and nothing above it,
      and it listens on loopback only. It has to be a server: a `file://` page
      cannot poll a stamp without the browser treating every render as a
      cross-origin fetch.
- [ ] **Nothing is served stale**: every answer carries `Cache-Control:
no-store`, so the reload after a render shows the new message and never
      the one the browser kept.
- [ ] **The server goes when nobody watches**: leave the preview closed for
      `NYD_PREVIEW_SERVER_IDLE_MIN` (10 minutes) → the process exits and takes
      `server.json` with it; `NYD_PREVIEW_SERVER_IDLE_MIN=0.1` makes that
      quick to test. A note left behind by a killed server is not believed
      either — the script pings it first and starts a fresh one.
- [ ] **A big image is linked, not embedded**: an inline part over
      `NYD_MAIL_INLINE_MAX_BYTES` (4 MB) is copied to
      `pages.v<N>/media/<key>/` and linked **relatively** — an absolute
      `file://` link is unreachable from a page served over http. Dropping a
      page from the cache takes its media directory with it.
- [ ] **The message on disk is the adapter's**: headless,
      `nyd adapter mail "<message id>" export_html` prints
      `exported message to <dir>`, and that directory holds `message.json`
      (written last, so a reader that waits for it never sees half a message),
      `message.html` whose `cid:` references point into `inline/`, and
      `message.txt`. A plain mail has no `message.html` and says so in the
      JSON.

### The preview window opens beside the TUI, not inside its column

`_lib/nyd_sway_place.py` places the window the way `edit_window.py` places the
editor: the anchor is the window the TUI runs in, and the preview either joins
an existing right-hand column or becomes a new one right of the anchor. The
anchor is read in the process the TUI calls (where the TUI still has the
focus), not in the detached worker, which may render for seconds first.

Both preview engines use it, so the Jira and Taiga `o p` are part of this.

- [ ] **One column becomes two**: with the TUI alone on the workspace, `o p`
      splits it 50:50 — the preview on the right, the TUI keeps its width on
      the left. It does **not** land inside the TUI's own column.
- [ ] **A second column is joined, not split**: with the TUI on the left and
      anything else on the right, `o p` puts the preview into that right-hand
      column (a tab of it under `workspace_layout tabbed`). Nothing gets
      narrower.
- [ ] **The TUI on the right stays rightmost**: with the TUI as the right-hand
      column, the preview becomes a column of its own beside it — it is not
      pushed into the column on the left.
- [ ] **A tabbed column counts once**: a right-hand column with three tabs is
      still one column, so the preview joins it instead of splitting anything.
- [ ] **The second `o p` moves nothing**: with the preview open, `o p` on
      another message re-renders into the same window and leaves the layout
      alone — the placement runs when a window is opened, not on every render.
- [ ] **Following the cursor never places anything**: walking the message list
      with the preview open produces no window and no sway command (the
      `row_change` hook does not even ask for the tree — `follow.log` beside
      `preview.html` shows the render, the sway log stays quiet).
- [ ] **The TUI is not disturbed while it works**: nothing is moved before the
      window exists, and a spawn that never produces one leaves the layout as
      it was — `NYD_PREVIEW_BROWSER=/bin/false` and then `o p` writes _no
      window of ours within 8s — placement skipped_ into
      `~/.local/state/not_yet_done/logs/mail-preview.log`, and the mark is
      cleaned up.
- [ ] **The escape hatch works**: `NYD_PREVIEW_PLACE=0` opens the window the
      old way, wherever sway would put it.
- [ ] **No sway, no placement**: with `SWAYSOCK` unset the script falls back to
      the plain browser start and still opens the page.
- [ ] **The layout decision itself**: `python3
~/.local/share/not_yet_done/scripts/_lib/nyd_sway_place.py --selftest`
      passes, and running it without arguments prints the plan for the focused
      window (`anchor con_id=… → join|split|none`).

## Mail: answering and composing (`e r` / `e n`)

Prerequisite: at least one account in `mail-adapter.yaml` carries an `smtp:`
block, and a second account deliberately does **not** — the refusal is part of
the test. Send to an address you own; there is no undo and no send-later queue.

The point of this block is that what leaves the machine is a proper mail: a
recipient reading HTML sees the reply above the quoted thread, a recipient
reading text sees text, and the copy in Sent is the same message.

### The buffer

- [ ] **`e r` opens on the right message**: cursor on a mail, `e r` → `$EDITOR`
      comes up with `From` (this account), `To` (the sender), `Subject`
      prefixed `Re: `, an empty line for the answer, and below it the
      attribution line and the original quoted with `> ` — no marker line.
- [ ] **`Re:` is not stacked**: answering a mail whose subject already begins
      `Re:` (any case) leaves it alone. A subject beginning with a non-ASCII
      letter (`Grüße`) survives too — it is a prefix check, not a byte slice.
- [ ] **`AW:` is left alone**: a German client's `AW:` prefix is not rewritten;
      the reply is `Re: AW: …`.
- [ ] **Reply-To wins**: a mail carrying `Reply-To:` prefills that address, not
      the `From:`. A mail sitting in the account's own Sent folder prefills its
      `To:` instead — answering yourself is not what that gesture means.
- [ ] **`e n` needs no message**: `e n` on a folder row in the tree opens an
      empty buffer with only the headers. The same key on the message list
      opens the same buffer — including in an **empty** folder, which has no
      row to stand on.
- [ ] **The draft survives**: quit `$EDITOR` without saving, press `e r` on the
      same message again → the buffer comes back with what was written, not a
      fresh template. The file is under
      `~/.local/share/not_yet_done/mail/drafts/<account>/`.
- [ ] **The quote is the message, not the layout**: answer a newsletter — the
      kind with a logo, a footer full of social icons and a tracking pixel. The
      quoted region holds its text and its real links; no CSS, no `<title>`
      line, no `![](https://…)`, no ladder of empty `>` lines, and no run of
      invisible padding characters before the first sentence. An image with an
      alt text stands as that text.
- [ ] **A plain original is quoted verbatim**: answer a mail written by hand in
      a text client → its blank lines and its spacing come through exactly as
      the writer left them. The tidying above is for markup the adapter
      converted, not for text somebody typed.

### The quote is part of the message

- [ ] **Untouched is quoted**: write an answer above the quote, save → the
      mail goes out and the recipient sees the quote below the reply.
- [ ] **Deleted is no quote**: delete the attribution and every `>` line,
      save → the mail goes out with the answer only. Not an error.
- [ ] **Edited is sent as edited**: trim the quote and type an answer BETWEEN
      its lines, save → the mail goes out, and the recipient sees exactly the
      trimmed quote with the answer in between.
- [ ] **Nothing written is refused**: `e r` and save the template unchanged →
      "the message is empty", nothing is sent, the draft stays.
- [ ] **An old draft still sends**: a draft saved before this change (with the
      `>>> quoted original …` line) sends without that line.

### What goes out

- [ ] **A plain mail stays plain**: answer a mail that has no HTML part → the
      received message is `text/plain`, and `>`-quoting is what the recipient
      sees. No HTML alternative.
- [ ] **An HTML mail is answered in HTML**: answer a newsletter or a mail from
      a web client → the received message is `multipart/alternative`, the HTML
      part shows the reply above a `<blockquote>` holding the simplified quote
      from the buffer (not the sender's own markup), and the text part is
      readable on its own.
- [ ] **Markdown is rendered**: `**bold**`, a list, a table and a fenced code
      block arrive as such in the HTML part, and as the source in the text
      part.
- [ ] **Own quotes look like inherited ones**: a `> quoted line` written by
      hand above the attribution arrives as a `<blockquote>` styled like the
      original's — same left border, same indent.
- [ ] **The thread holds**: the answer appears IN the thread in the
      recipient's client (`In-Reply-To` and `References` are set), not as a new
      conversation beside it.
- [ ] **Nesting**: answering a mail that is itself an answer produces a quote
      inside a quote, the way a mail client shows a thread.
- [ ] **`quote_images: placeholder`**: set it on an account, answer a mail with
      a signature logo → the quote shows its alt text instead of
      `![…](cid:…)`, and the reply carries no image. With `attach` (default),
      deleting the `![…](cid:…)` line from the buffer leaves that image behind
      too.

### After the send

- [ ] **Every recipient is named**: a mail carrying a `Cc:` (and a `Bcc:`)
      reports `sent to … (cc …)`. A silent `Cc` in the report reads as a `Cc`
      that never made it into the envelope.
- [ ] **The copy is in Sent**: the sent mail appears in the account's Sent
      folder (in nyd after `r`, and in Thunderbird), marked read.
- [ ] **`sent_folder:`**: name a different folder on the account → the copy
      lands there instead.
- [ ] **The ↩ glyph**: the answered message shows the answered flag in the flag
      gutter after a refresh, and Thunderbird shows it too.
- [ ] **The draft is gone**: the file under `drafts/<account>/` no longer
      exists.

### From the command line

The same actions run headless, and the draft is the same file — which is the
point: a mail begun in the TUI can be finished from a script, and back.

- [ ] **The editor opens the adapter's own file**: a `reply` run from
      `nyd adapter mail` with no `-m`/`--file` launches `$EDITOR` on
      `drafts/<account>/reply-….md`, not on a file in `$TMPDIR`. Saving and
      quitting sends it, and the file is gone afterwards.
- [ ] **Text supplied non-interactively lands in the draft too**: send with
      `-m -` (stdin), `-m '<text>'` or `--file <path>`. If the send is refused,
      the buffer is on disk holding exactly that text, and the next `reply`
      opens on it rather than on a fresh template.
- [ ] **A refusal is said once**: the `nyd: …` line names the reason a single
      time, not twice separated by a colon.
- [ ] **The guard holds headless**: `--file` a buffer with a word typed into
      the quoted region → refused, exit status 1, nothing sent, draft kept.
      Sending the same file again is refused again.

### When it cannot send

- [ ] **No `smtp:` block**: `e r` on a message of the account without one is
      refused with a message saying the account can read mail but not send any.
      Nothing opens half-way.
- [ ] **A foreign `From`**: change the `From:` line to another account's
      address, save → refused by name, with the advice to open that account's
      subtab. Nothing is sent from either mailbox.
- [ ] **An empty body**: save a buffer with headers and quote but nothing
      written → refused, draft kept.
- [ ] **A server that is not there**: point `smtp.host` at an unreachable host
      → the send fails with the transport error, the draft is still on disk,
      and `e r` re-opens it. Nothing is in Sent, and the original carries no ↩.
- [ ] **A rejected password**: a wrong submission password is reported as an
      authentication failure and asks again on the next attempt, rather than
      being replayed silently.
- [ ] **Sent, but the copy failed**: point `sent_folder:` at a folder that does
      not exist → the mail still goes out and the result says the copy could
      not be filed. It must NOT read as a failed send: that is what makes
      somebody send a second copy.

## Mail: marking, flagging and moving (`a s` / `a f` / `a m`)

Prerequisite: a second mail client — Thunderbird, a webmailer — open on the
same account. The point of every check here is that the _server_ changed, not
that nyd redrew a row: what the other client shows is the verdict.

Pick a mailbox you do not mind touching. A move is undone by moving the message
back, and that is the only undo there is.

### Marking and flagging

- [ ] **`a s` toggles**: cursor on an unread mail, `a s` → the row loses its 📩
      and the folder's unread count drops by one. `a s` again brings both back.
      Thunderbird agrees, without a manual refresh in nyd.
- [ ] **The status line says which way it went**: the message is
      `marked read` or `marked unread` — never a bare "done", which would not
      tell you what a toggle did.
- [ ] **`a f` toggles the star**: `a f` on an unflagged mail puts ⭐ in the flag
      gutter, `a f` again removes it. The gutter keeps its column alignment
      while it happens — the flag mask is computed per page, so a page where
      nothing is flagged has no ⭐ slot at all until the first flag arrives.
- [ ] **Both survive a reload**: `r` after either toggle keeps the new state.
      Anything that comes back is a row the pane redrew from a stale cache.
- [ ] **Marked from the outside**: mark the same mail read in Thunderbird, then
      `r` in nyd → nyd shows it read. `a s` from there marks it _unread_, which
      is the toggle reading the server's state rather than its own memory.

### Moving

- [ ] **`a m` offers this account's mailboxes**: the picker lists the folders
      of the account the message belongs to, and only selectable ones — no
      `\Noselect` parent, and not the folder the message is already in.
- [ ] **The list opens at once**: the picker appears on the keypress with no
      pause. It is served from the folder cache the tree already filled; a
      visible stall means it went to the network on the UI thread.
- [ ] **A move moves**: pick a target → the status line says
      `moved to <folder>`, the row is gone from the source pane, and the
      message is in the target folder in Thunderbird. Its unread state and its
      flag came along.
- [ ] **The move is not a copy**: the source folder does not still hold it —
      check in Thunderbird, not in nyd, because a stale pane would look the
      same.
- [ ] **Deleting is this action**: `a m` → the account's trash folder. That is
      the whole delete story; there is deliberately no separate `delete`.
- [ ] **A move back restores it**: from the trash, `a m` → the original folder.
- [ ] **Cancel does nothing**: open the picker, press escape → no status
      message, no change, no reload.
- [ ] **Every account**: run the move once per subtab. Gmail is the one to
      watch: its folders are labels, so a move into `[Gmail]/Trash` removes
      the mail from `All Mail` too, and a move into a label does not remove it
      from the inbox.

### What must not happen

- [ ] **Nobody else's mail is deleted**: on an account whose server has no
      `MOVE` capability, nyd copies, marks and expunges _by uid_. Mark an
      unrelated message deleted in Thunderbird first (without expunging), move
      a different one in nyd, then look: the unrelated message must still be
      there. A bare `EXPUNGE` would have taken it.
- [ ] **A server that can do neither refuses**: an account offering neither
      `MOVE` nor `UIDPLUS` reports that it cannot move safely and changes
      nothing — no half-move that copied the mail and left the original.
- [ ] **A renumbered mailbox stops all three**: if the folder's `UIDVALIDITY`
      changed under you, `a s`, `a f` and `a m` are refused with the
      "renumbered" error rather than acting on whatever now carries that uid.

## Script menus on leaders (`x m` / `q m`) and the mail keys on `a`

The view-script menu moved from a bare `x` to `x m`, the per-table SQL-script
menu (`node_scripts`) from a bare `q` to `q m`, and the mail compose keys from
the `e` leader onto `a`.

- [ ] **Mail compose**: on the folder tree `a n` opens a new message; on the
      message list `a n` opens a new message and `a r` a reply to the mail under
      the cursor. `e n` / `e r` do nothing any more.
- [ ] **Mail preview**: `a p` on the message list hides and shows the preview
      pane; a bare `p` no longer toggles it.
- [ ] **Script menu**: `x m` opens the script menu on the Mail message list,
      on Tasks (both levels) and on Trackings. A bare `x` only starts the chord;
      the which-key popup shows the `x` group ("Scripts ...").
- [ ] **SQL-script menu**: SQLite, `Tables` → a table → `q m` opens that
      table's SQL-script menu; inside `Rows` `x m` still opens the view scripts,
      and the two menus are different lists.
- [x] **Saved-query menu on `q m`**: on Trackings (and Jira), where
      `query.menu_key: q m` shares the chord with the default
      `open_scripts_menu`, `q m` opens the saved-query menu instead of doing
      nothing.

## A view file that does not load: reading and copying the problems

A broken `views/*.yaml` keeps its tab and draws a configuration-error panel
instead of its content. One duplicate key in a shared YAML anchor is reported
once per subtab that uses it, so the list is routinely longer than the
terminal — these points are about getting all of it out of the app.

Set up by breaking one view file on purpose: give an action on a child level a
bare key that a global chord already claims (`key: o` under a level whose tab
also has `o s` / `o k` bound), then start the TUI.

- [ ] **The tab is still there**: the broken file's tab appears (last, without
      its icon) and opens the error panel with the file path and the count.
- [ ] **The list scrolls**: `↓`/`j`, `PageDown`, `End` walk down it, `↑`/`k`,
      `PageUp`, `Home` back up. The bottom row says how many problems are
      still below, and stops saying it at the end.
- [ ] **The wheel scrolls it too**, by `mouse.wheel_rows` a notch.
- [ ] **A drag selects**: pressing and dragging over the panel highlights the
      text and copies it on release; a double click takes the word, a triple
      the line. (Before this the panel was in no mouse region at all, so a
      drag anchored nowhere and nothing could be selected.)
- [ ] **`y` copies everything**: the clipboard holds the file path, the count
      and every problem — including the ones off the bottom of the screen —
      and the bar confirms how many.
- [ ] **The hint row names the real key**: it says whatever
      `global.show_notifications` is bound to (`[f10]` by default, `[z l]` on
      a config that moved it), never a hard-coded `f10`.
- [ ] **The bar summarises, the log carries the detail**: the bottom bar shows
      one line per broken file (`<tab>: N configuration problem(s) — [key]
lists them`), not N lines. With `notifications.max_messages: 1` and two
      broken files, only the last summary is on the bar — and both files'
      problems are still in the log.
- [ ] **The notification centre has them**: `f10` (or your binding) lists every
      problem, `e` narrows to errors, `y` copies the one under the cursor, `Y`
      the whole log, `o` hands it to `$EDITOR`.
- [ ] **The panel is not a mode**: on the broken tab the digits still switch
      tabs, `:` still opens the command line, and the `g…` link chords still
      resolve.
- [ ] **A reload re-reports**: `:config` → save a still-broken file → the
      summary and the log entries appear again.

## Jira: the editor's buffer is not the mirror an export overwrites

The `e e` editor and `export_workspace` (what `o p` runs) used to share one
`ticket.md`. An export landing between the editor's save and its `mv … .done`
handed the frontend the export instead of the buffer — the edit vanished
without a message. The editor now owns `ticket.edit.md` in the same folder.

- [ ] Jira tab, a ticket with attachments: `e e` opens
      `<workspace>/<KEY>-<slug>/ticket.edit.md`, not `ticket.md`
- [ ] `attachments/<name>` image links in that buffer still resolve (the
      file sits next to the `attachments/` folder)
- [ ] **The regression**: with the editor open and edited but not yet
      saved, press `o p` in the TUI (or run `export_workspace` from the
      CLI), then save and quit the editor → the edit lands in Jira, the
      TUI reports the write, nothing is silently swallowed
- [ ] `o p` still shows the server state: `export_workspace` keeps
      rewriting `ticket.md` on every run and never touches
      `ticket.edit.md`
- [ ] Without a configured `ticket_workspace`, `e e` still falls back to a
      throwaway `$TMPDIR` file and commits normally

## Jira: a literal backtick no longer blocks the Markdown editor

A backtick is plain text in Jira, but the Markdown→wiki direction read a
literal pair as inline code and handed back `{{…}}`, so the round-trip guard
refused `e e` for every ticket whose description or any comment mentioned a
command in backticks. `wiki_to_md` now escapes a literal backtick (`\``) and
`md_to_wiki` restores it.

- [ ] A ticket with a comment containing `` `ls -la` `` (typed literally in
      Jira) → `e e` opens; the buffer shows `` \`ls -la\` ``
- [ ] Save without touching that comment → `No changes`, nothing written
- [ ] Edit another comment in the same buffer and save → only that comment
      changes; the backtick comment stays byte-identical in Jira
- [ ] Type `` `code` `` (unescaped) into the description and save → Jira
      shows it as monospace (`{{code}}`)
- [ ] CLI: `nyd jira do to_markdown <KEY> > t.md` then
      `nyd jira do from_markdown <KEY> --file t.md` on such a ticket → no
      write, no refusal

## Jira: a one-line `{code}x{code}` survives the Markdown editor

Jira renders opener, body and terminator on one line as a one-line code
block. The converter only knew the standalone forms: the glued opener read as
prose and the decoupled terminator as a fresh opener that swallowed the rest
of the text, so the round-trip guard refused the ticket (or, unguarded,
`ticket.md` showed an empty fence). Glued openers are now decoupled like
glued terminators, for `{code}`, `{noformat}`, `{quote}` and `{panel}`.

- [ ] A ticket whose description contains `{code}ls -la{code}` on one line →
      `e e` opens; the buffer shows a three-line fence with `ls -la` inside
- [ ] Save untouched → `No changes`; edit prose elsewhere and save → the
      one-liner in Jira still renders as a code block
- [ ] `{quote}one line{quote}` and `{panel:title=T}one line{panel}` in a
      comment → `e e` opens, the quote and the titled panel survive a save
- [ ] `o p` on such a ticket → the preview shows the code block, not an empty
      one followed by a stray `{code}`

## Actions take named arguments from the view YAML

A `type: node` (or `on_container` custom) binding can carry `args:`. Each
value keeps its YAML type, text values expand placeholders on the parsed
value, and the App checks the result against the parameters the adapter
declares (`NodeAction::params`, listed by `nyd <instance> help --full`) before
the action runs. Hooks take the same block as `with: { args: {…} }`.

- [ ] A binding with `args: { limit: 20, name: "{cell:key}" }` on an action
      that echoes its context → the adapter sees `limit` as an integer and
      `name` as the selected row's key column
- [ ] `args: { limit: "20" }` → the adapter sees text; against a declared
      `int` parameter the reader coerces it, so the action still runs
- [ ] `{node_id}` with `target: parent` → the parent's id, not the row's
- [ ] `{query}` with an applied query → its text; without one → empty string
- [ ] `{workspace}` on Jira → the instance's data directory
- [ ] `{cell:nope}` (a column the row lacks) → a notification
      `action '…': argument 'name': nothing resolves the placeholder
{cell:nope}`; the action does not run
- [ ] A required declared parameter left out of `args:` → one notification
      naming it; the action does not run
- [ ] Confirm loop: an action that asks for confirmation and takes args →
      after confirming, the adapter sees the same arguments on the second
      call
- [ ] `args:` on a `type: create` action → the view file is refused at load
      with a message that names the level and points at the plan
- [ ] `args: { limit: 2.5 }`, `args: { limit: null }`,
      `args: { limit: { a: b } }` → each refused at load with a message
      naming the key
- [ ] Hook: `with: { args: { limit: 20 } }` on a `connected` binding → the
      action receives it; a wrong kind against a declared parameter → the
      hook fails with `arguments for '<action>': …` in the log and startup
      continues

## Named arguments reach the editor path

`prepare` and `execute` take the action's arguments, `type: edit` bindings
carry `args:`, and the CLI's `--arg` serves every input shape. The editor
session resolves the set once before `$EDITOR` opens and reuses it on every
save. The return direction is `EditorPrep::args` and
`ActionDispatch::OpenEditor { args }`.

- [ ] Jira view, `- { key: 'e e', id: edit_markdown, type: edit, args: { workspace: /tmp/nyd-smoke, buffer: draft.md } }`
      → `e e` opens `/tmp/nyd-smoke/<KEY>-<slug>/draft.md`, `attachments/`
      sits next to it, and a save lands in Jira
- [ ] Same binding with `args: { workspace: "{workspace}/tickets" }` → the
      folder lives under the instance's data directory
- [ ] `args: { buffer: 20 }` (an int against a text parameter) → the
      notification names `buffer` and the editor never opens
- [ ] `args: { nope: x }` → refused before the editor opens, message names
      `nope`
- [ ] `commit_on_save` editor with args → the second and third save still
      write (the same set reaches every `execute`)
- [ ] CLI: `nyd adapter jira:issue <KEY> edit_markdown --arg workspace=/tmp/nyd-smoke`
      → `$EDITOR` opens on a buffer under `/tmp/nyd-smoke`; `--arg buffer=`
      (empty) falls back to `ticket.edit.md`
- [ ] CLI: `--arg` on a form, picker and files action of any adapter → no
      refusal ("named arguments reach only dispatch actions" is gone); an
      undeclared key on an action without parameters is accepted
- [ ] CLI: `nyd adapter jira:issue help --full` lists
      `--arg workspace=<path>` and `--arg buffer=<text>` with the default
- [ ] Postgres tab, open the query editor on a schema → the editor session
      knows database and schema (they arrive as `OpenEditor.args`, no
      behaviour change visible)
- [ ] SQL-core script level, `e` on a script → the editor opens the right
      script (`OpenEditor.args["script"]`)
- [ ] `args:` on a `type: create` binding → refused at load, the message
      points at the plan

## Action aliases on the adapter block (`aliases:`)

An instance's adapter block can declare `aliases:` — a new action name that
stands for an existing action with arguments filled in. The alias is applied
by `host::decorate_instance` right after the factory builds the adapter, so
TUI, CLI and hooks all see it as a real action.

- [ ] Tasks view, `aliases: { my-toggle: { action: toggle-tracking } }` and
      `- { key: s, id: my-toggle }` → `s` toggles a tracking exactly as
      `toggle-tracking` did; the action bar and `o s` list `my-toggle`
- [ ] `label: track it` on the alias → the bar and overview show that label
- [ ] `nyd tasks help --full` lists the alias next to its target, its
      `args:` as the parameters' defaults
- [ ] Jira view, `aliases: { edit_here: { action: edit_markdown, args: { buffer: here.md } } }`
      bound on `e h` → the editor opens `here.md`; a binding with its own
      `args: { buffer: mine.md }` wins over the alias
- [ ] Alias with `args: { nope: 1 }` on a target that declares parameters →
      the invocation is refused, the message names the alias and `nope`
- [ ] Alias with `args:` on a target that declares no parameters → refused
      the same way
- [ ] Alias bound on a level that lacks the target → a notification naming
      the alias and the target; nothing runs
- [ ] `aliases: { toggle-tracking: {…} }` (name equals an existing action) →
      the real action is listed once and runs unchanged
- [ ] Loader errors, each refuses the view file with the instance in the
      message: empty name, empty `action:`, name equal to `action:`, an
      alias pointing at another alias
- [ ] `nyd adapter <inst> do --id <alias-without-args>` → runs the target;
      the same with an alias that carries args → refused with "invoke it on
      the node"
- [ ] A view file without `aliases:` → no change at all (the adapter is not
      wrapped)
- [ ] `NYD_ANON=1` on any tab → every method still works behind the mask
      (`r` reload, credential prompt, reminders on the calendar tab) — the
      anon decorator lost its seven dead forwards

## Grouped tracking (`group_paths` on the adapter)

`group_paths` is a setting of the tasks/trackings adapter: regexes over the
task's label path (`/Root/Child/Leaf`). First match = the task's group, no
match = one shared rest group; two trackings only get in each other's way
inside one group — a start stops the running ones of its own group, a move
collides only with its own group. Set
`config_inline: '{ group_paths: ["^/Work"] }'` on both tabs, with a tree
`Work/A`, `Work/B`, `Other/C`, `Other/D`.

- [ ] `s` on `C`, then `s` on `A` → both show `⏱` (different groups)
- [ ] `s` on `B` → `A` loses its `⏱`, `B` gains it, `C` keeps it
- [ ] `s` on `D` → `C` stops, `D` runs (the rest group is one group)
- [ ] `s` on a running task → it stops, nothing else changes
- [ ] The same four steps from the trackings tab (`s` on an entry, on a
      duration-tree row and on a condensed cell) behave identically, and the
      tasks tab's markers follow live
- [ ] `nyd tasks <id> help --full` lists `group_paths` on `toggle-tracking`
      (an invocation can still override the adapter's list)
- [ ] An alias with `args: { group_paths: [] }` bound on `S` → that key stops
      everything else, `s` keeps honouring the groups
- [ ] `config_inline: '{ allow_parallel: true, group_paths: ["^/Work"] }'` →
      the tab does not open and reports "group_paths cannot be combined with
      allow_parallel: true"; no action of it runs
- [ ] `config_inline: '{ group_paths: ["("] }'` → the tab does not open and
      the message names `group_paths[0]` and the regex error
- [ ] Trackings tab, `a p` (paste-move) onto a day whose free time is covered
      by trackings of **another** group → the move lands (the other group is
      not an obstacle); onto a day packed with trackings of the **same**
      group → "Move failed: Tracking would overlap …"
- [ ] `M` (the move form) with an explicit start inside another group's
      interval → moves; inside its own group's interval → refused
- [ ] `ctrl+n` outline: `-t` on `A` and `C` under the default policy →
      "Only one task can be tracked at a time"; the same buffer is accepted
      when the adapter policy is grouped — not reachable from the outline
      today (the outline always runs under the adapter's configured policy),
      so this only verifies the refusal
- [ ] Waybar reads `⏱ 2` while two run; hovering lists both as full task
      paths (`/Work/A — 5s`), one per line; the pill hides once the last one
      stops

## Action hook (`action_invoked`)

Every instance fires `action_invoked` for every action run on one of its
nodes; the host adds it, no adapter support needed — it is the one event hook
an adapter fires while it runs, tracking toggles included. Bind a script that
appends `action phase node_id label` from its payload to a file, in
`jira.yaml` (or any tab with an editor action) as
`hooks: { action_invoked: [ { script: tasks/on_ticket.py, when: { action: [edit_markdown, "script:html_preview.py"] } } ] }`,
and the same script without `when:` in `tasks.yaml`.

- [ ] Jira: `e e` on a ticket → `edit_markdown prepare <key> <summary>` at
      once (before the editor opens); saving adds `edit_markdown execute …`;
      quitting without a save adds nothing more _(login-blocked; the Tasks
      box below shows the same prepare/discard behaviour on `edit`)_
- [ ] Jira: `o p` → `script:html_preview.py script <key> <summary>`; `o b`
      (not in the list) writes nothing _(login-blocked)_
- [x] Tasks: `s` (toggle) writes `toggle-tracking invoke …`, `e e` writes
      `edit prepare …`, `x` + a script writes `script:<name> script …`
- [x] Tasks: an action that asks `(y/n)` writes **one** line on the question
      (`delete invoke …` — it _was_ invoked) and a second one on `y`
      (`delete execute …`); `n` adds nothing more. Phases are the whole
      point: a sink can tell "asked" from "did".
- [x] Tasks: an alias (`toggle-tracking-solo`) is reported under the **real**
      id (`toggle-tracking`); `label` stays the node's, not the alias'
- [x] `nyd adapter tasks <id> toggle-tracking` → one line before the command
      returns (the runner is awaited). Phase is `invoke`, same as from the
      TUI, and the label is there — the CLI resolves the node too.
- [x] `when: { action: edit }` (a single id) parses; `when: { action: nope }`
      never fires and reports nothing
- [x] A hook script that runs `nyd adapter tasks … <action>` itself triggers
      no second `action_invoked` (depth guard) — the nested call succeeds,
      it just publishes nothing
- [x] Batch/table scripts (`scope: filtered_set` / `table`) write nothing

Tracking toggles are the case the autotrack scripts live on, so check them
against the grouped-tracking tree above (a toggle carries no task path — the
script resolves `node_id` against the tree itself):

- [x] `s` on `A` → one `toggle-tracking invoke` line appears within a second,
      the TUI stays responsive
- [x] `s` on `B` → one line for `B`; the implicit stop of `A` the policy
      performs is **not** a second line (only the invoked action reports)
- [x] The same from the trackings tab writes the same line, with the
      trackings instance in the payload's `instance` (and `node_type`
      `tracking:entry`)
- [x] A stop made past the adapter
      (`cargo run -p not-yet-done-task-cli -- track stop`) writes nothing
- [x] Payload and log files sit in `~/.local/state/not_yet_done/hooks/`;
      the JSON carries `hook`, `instance`, `action`, `phase`, `node_id`,
      `node_type`, `label`

And the runner itself, whichever hook drives it:

- [x] Make the script exit 1 → the TUI keeps working, the failure lands in
      `~/.local/state/not_yet_done/hooks/runner.log` naming the log file; the
      CLI prints it on stderr, exit code unchanged
- [x] Make the script `sleep 70` → after 60 s it is killed and reported as
      timed out; later actions fire again. The bindings behind it only run
      once it is gone — they are sequential.
- [x] Bind `script: nope.py` → each fire logs `script … not found`, the
      action itself still succeeds
- [x] A binding with both `run:` and `script:` (or neither) is reported per
      fire, the other bindings of the hook still run
- [x] Edit `tasks.yaml` while the TUI runs (`:config tasks`) and save → the
      next action fires the hook **once**, not twice. This used to fire
      **zero** times: the single-view reload rebuilt the adapter past
      `decorate_instance`, so the reloaded tab lost its `aliases:`, stopped
      publishing `action_invoked` and had no runner. Fixed; two reloads in a
      row still give exactly one line (the runner holds the adapter weakly).

## Tree predicates — path values (`[in_tree, /Root]`)

Needs two tasks of the same description in different places, e.g. a root
`Globex` and a second `Globex` under another root `Archive`, each with a
tracking today.

- [ ] Trackings tab, query `[in_tree, Globex]` → trackings of **both**
      subtrees show up (a plain name matches every task of that name).
- [ ] Same query with `[in_tree, /Globex]` → only the root one's
      trackings; `[in_tree, /Archive/Globex]` → only the nested one's.
- [ ] `[in_tree, /Nope/Globex]` (missing segment) → the tab is empty, no
      error; a plain `[in_tree, Nope]` behaves the same.
- [ ] `[in_tree, '/Globex/Client %/Tickets']` → every branch whose
      middle segment LIKE-matches contributes rows.
- [ ] CLI parity: `nyd adapter trackings ls -q '<query>'` with the same
      four bodies gives the same rows as the tab.

## Tracking predicate — `[has_live_successor, true]`

Needs a tracking moved twice (move it, then move the result again), a
tracking split once with one part deleted afterwards, and one moved
tracking whose result was deleted.

- [ ] Trackings tab, query `[has_live_successor, true]` → the twice-moved
      original **and** its intermediate move, the split original; not the
      one whose result was deleted.
- [ ] Query from the README ("every tracking once, without its moves") →
      each original once, dimmed with its original times, plus every
      never-moved live tracking; no successor rows.
- [ ] `[has_live_successor, maybe]` → load error naming `true or false`.
- [ ] Tasks tab, `[has_live_successor, true]` → load error naming the
      predicate, not an empty list.
- [ ] CLI parity: `nyd adapter trackings ls -q '<query>'` gives the same
      rows as the tab.

## Query menu — duplicate (`ctrl+u`)

Needs a content tab with saved queries (one with a shortcut and ★), one
extended query (`++name`), and a node-scripts level with a script.

- [ ] `q`, select the ★ query, `ctrl+u` → a small ✦ panel "Duplicate
      '<name>'" centred on the menu, slightly lighter than the menu,
      prefilled with the name; Enter right away → "'<name>' already
      exists" under the field, the form stays open.
- [ ] Type a name another entry has → the same error; `esc` → back in
      the menu, nothing created.
- [ ] Type a new name, Enter → notification "Duplicated …", the editor
      opens with the source's body; `:q` without changes → the copy is in
      the menu, without `[key]` and without ★; the source keeps both.
- [ ] Edit the copy, save → the copy changes, the source does not.
- [ ] Duplicate the extended query → the copy opens as a Markdown
      document and runs as an extended query.
- [ ] Scripts menu (`q` on the script level), `ctrl+u`, new name → the
      script file is copied and opened in the SQL editor; the copy has no
      `[key]`.
- [ ] Hint bar of both menus shows `duplicate`.

## Query menu — rename (`ctrl+n`)

Needs a content tab with saved queries (one with a shortcut and ★), one
extended query (`++name`), a node-scripts level with a script that has a
shortcut, and a create action with editor templates (`a t`) where one
template has a chord.

- [ ] `q`, select the ★ query, `ctrl+n` → a small panel "Rename '<name>'"
      over the menu, prefilled with the name, submit button "Rename".
      Enter right away → back in the menu, nothing renamed.
- [ ] `ctrl+n` again, type a name another entry has → "'<name>' already
      exists" under the field; clear the field, Enter → "Enter the new
      name"; `esc` → back in the menu, nothing renamed.
- [ ] Type a new name, Enter → notification "Renamed '<old>' to '<new>'";
      `q` again → the entry carries the new name, still with `[key]` and
      ★, the old name is gone; the shortcut applies the query.
- [ ] Apply a query, then rename it → the status bar shows the new name
      without a reload.
- [ ] Restart the TUI → the renamed ★ query is applied at start.
- [ ] Rename the extended query → it keeps running as an extended query
      (the file moves inside `extended_queries/`).
- [ ] Scripts menu (`q` on the script level), `ctrl+n`, new name → the
      script file is renamed on disk, the menu shows `[key]` on the new
      name and the chord runs the renamed script.
- [ ] Template menu (`a t`), `ctrl+n` on the template with a chord → the
      file under `templates/<action>/` is renamed, the chord creates with
      the renamed template.
- [ ] Hint bar of all three menus shows `rename`.

## CLI — a view file that does not parse is named, not dropped

Put a `views/broken.yaml` with `tab:` + `adapter:` and a bad head, e.g.
`hooks: 5`, next to the real views.

- [ ] `nyd adapter` lists the good instances and ends with
      `view file skipped, it did not parse: <path>: hooks: invalid type …`.
- [ ] `nyd adapter broken help` fails with `no adapter instance 'broken'
configured (known: …)` followed by the same skipped line, so a stale
      binary that predates a new view key points at the file, not at the
      config.

## Date words — calendar days and bare periods

Trackings tab, `q e` on the active query (or `nyd adapter trackings ls -q`).

- [ ] `[started_at, gt, today]` → every tracking started since midnight,
      including ones from early this morning. Before, this was "later than
      right now" and always empty.
- [ ] `[started_at, gt, yesterday]` → since yesterday 00:00, not "the last
      24 hours".
- [ ] `[started_at, gt, last month]` → since the first of the previous
      month. Before, `last month` read as `last mon…` and gave last Monday.
- [ ] `this week` → since Monday 00:00; `last year` → since January 1 of
      last year. Both used to stay unresolved text.
- [ ] `last monday` and `tomorrow morning` are unchanged.

## Kimai — an unknown entry names the nearest tokens

- [ ] `nyd adapter kimai create --field entry=acme_website_development --field begin=<tomorrow 08:00> --field duration=900`
      with a token whose customer segment is wrong → the error says
      `unknown entry`, then `closest:` with at most five tokens that share
      slug segments (project/activity), the total count and the hint to
      `entry_combos values`. Nothing is created.
- [ ] A token sharing no segment at all (`entry=nope`) → `for example:` with
      the first few tokens instead of the whole list.

## Kimai — saved queries

Kimai tab with the `query:` block of `docs/examples/views/kimai.yaml`.

- [ ] Open the tab → the list starts at the view's `default` (`begin:`),
      not `lookback_days` ago.
- [ ] `q m` lists the files under
      `~/.local/share/not_yet_done/kimai/<instance>/queries/`; enter on
      `since [date]` → only entries from that date on; edit the file's
      `begin:`, apply again → the window follows.
- [ ] A query with `project: <a name two customers share>` → entries of both;
      `<Customer>/<Project>` → only that one.
- [ ] `where: [duration, '>=', 28800]` → only entries of 8 h and more; the day
      totals sum only those.
- [ ] `project: nope` → the status bar says `no project named 'nope'`; the
      list is not silently empty.
- [ ] `begin: ${from}` → applying asks for `from`.

## Kimai — own timesheets the listing leaves out

Needs own timesheets on a project the API refuses (403, e.g. a closed one
the user's teams no longer reach) and its id/name under `names:` in
`kimai-adapter.yaml` (see `docs/examples/views/kimai-adapter.yaml`).

- [x] `nyd adapter kimai scan-hidden --field from=<start of year>` → after a
      few minutes `fetched N ids one by one: K own timesheets since … are
    left out of the listing (h:mm h)`; a second run fetches only ids that
      are new or went unanswered.
- [x] `nyd adapter kimai ls -q 'begin: …'` over a week with such entries →
      they are listed with the configured project name; the week's total
      matches Kimai's weekly view.
- [ ] Kimai tab, same week → the entries appear, day and week totals include
      them.
- [ ] Remove the `names:` entry → the rows show `#<id>` instead of the name.
- [ ] A saved query `project: <the configured name>` → only those entries,
      no 403 from the server; `project: [<it>, <a visible one>]` → both.
- [ ] Delete a visible entry in the Kimai web UI, reload the tab → it is gone
      (re-fetched once, dropped from the index), not kept from the index.

## Kimai — the query's periods in the table payload

Kimai tab, a `scope: table` script that dumps its payload (or
`sync_hours_to_sqlite.py` from `~/.local`).

- [ ] Query `begin: 2026-10-26` → the payload carries
      `"periods": [{"begin": "2026-10-26T00:00:00+01:00", "end": null}]`.
- [ ] `begin: monday` plus `end: today` → `begin` is this week's Monday at
      00:00, `end` today at 23:59:59.
- [ ] No `begin:` → `begin` is `lookback_days` ago, at the current time of day.
- [ ] `where: [begin, '>=', …]` → `"periods": null`;
      `where: [duration, '>=', 600]` → the periods stay.
- [ ] `sync_hours_to_sqlite.py` with a query starting on a Thursday → opens
      in the split, stops with "not on a Monday at 00:00", nothing written.
- [ ] Query from a Monday two weeks back, no `end:` → the split shows only
      complete past weeks plus the left-out week, asks `[y/N]`; `n` → the
      editor report says "Aborted", the database is unchanged; `y` → written.

## Notes — a renamed ancestor keeps its directory

Tasks tab. Pick a task with notes (`n` opens the file) whose parent has
notes too, e.g. `/Alpha/Beta`.

- [ ] Rename the parent to `Alphonse` past the adapter
      (`cargo run -p not-yet-done-task-cli -- task edit <id> --description
Alphonse`), which does not move directories, then `n` on
      `Beta` → the same notes file opens; the parent directory on disk is
      still `<sid>_alpha`, found by its short-id prefix.
- [ ] Rename the parent in the TUI editor instead → the adapter moves the
      directory to `<sid>_alphonse`; `n` on `Beta` opens the same file.
- [ ] Leave both `<sid>_alpha` and `<sid>_alphonse` on disk → the one
      matching the current name wins; a `<sid>_alpha_deleted_at_…`
      directory is never picked.

## systemd — what a unit needs, and what it is ordered against

Needs the systemd tab (`docs/examples/views/systemd.yaml`) and a user unit
with dependencies, e.g. `pipewire.service`.

- [x] Services tab: the rows now carry an expand marker — but only the ones
      that need something. A unit with no `Requires=`/`Wants=` of its own
      shows none, and `enter` on it still drills into Properties.
- [x] `enter` on `pipewire.service` unfolds it in place: `dbus-broker.service`,
      `pipewire.socket`, `session.slice`, `basic.target` as `requires`,
      `wireplumber.service` as `wants`. `enter` again on `basic.target`
      unfolds that one a level deeper; `h` / collapse folds it back.
- [x] The header changes with the cursor: on a unit row the Services columns,
      on a dependency row `Unit / Relation / Active / Sub / Load /
Description`. Unit rows leave `Relation` blank rather than borrowing a
      neighbour's value.
- [x] A unit that appears twice in one branch (`enter` down until a name
      repeats) shows once with `(cycle)` in `Relation` and does not unfold
      further.
- [x] `D` on a unit row opens the ordering level instead: `after` rows are
      what it waits for, `before` rows what waits for it. It does not unfold
      — one hop is all there is — and `h` walks back up.
- [x] `q` on the ordering level offers its own template — "Filter the
      ordering. Columns: name, relation, active, sub, load, description", with
      `[relation, =, after]` as the first example — and not the Services one.
      The `+new` entry needs a name first: `enter` on an empty filter with no
      saved queries does nothing at all.
- [x] And the query it offers is applied to the level it was written on.
      `Q` opens the same template as an ad-hoc filter — it used to be claimed
      only while the nav stack was empty and did nothing here — and saving
      `[relation, =, after]` drops the single `before` row from a six-row
      ordering list, leaving the five `after` ones under an unchanged
      breadcrumb with `Query applied` in the status bar. The filter belongs to
      the level and to nothing else: `h` back out and the Services list is
      unfiltered and still sorted `Unit ▲`, drill in again and the `before` row
      is back. This used to end in `Fetch failed: unknown systemd column
'relation' — valid columns: name, description, load, active, sub,
enabled, …`, the _Services_ column set, because the pane sent its query
      against its root whatever level was on screen. The adapter was innocent
      all along and still answers the same thing headless:
      `nyd adapter systemd 'service:<unit>' ls --type systemd:order
-q 'query: [relation, =, after]'`.
- [x] `a s` / `a x` on a dependency row act on _that_ unit, whatever kind it
      is. Measured on a throwaway pair, a parent with `Wants=` on a child:
      `a x` under the parent asks "Stop <child>? Whatever depends on it stops
      too." — naming the dependency, not the row it hangs under — and on `y`
      both the dependency row and the child's own top-level row flip to
      `inactive / dead` in place, while the parent stays `active` because
      `Wants=` is soft. `a s` brings it back the same way. The `a` menu there
      offers exactly d/D/e/E/m/p/r/s/u/x: `a k` (kill), `a l` (reload),
      `a f` (reset failed) and `a j` (follow the journal) are not on it.
- [x] Timers tab: both levels are there — but the service a timer triggers is
      an _ordering_ edge, never a needs edge, so `D` finds it and `enter` does
      not. A minimal timer needs nothing of its own: it carries no expand
      marker at all and `enter` drills into Properties, while `D` lists its
      service as a `before` row. A packaged one is no different — `man-db.timer`
      needs `-.mount` and `sysinit.target` and nothing else, and `man-db.service`
      shows up only among its ordering rows. The Timers level already carries a
      `Triggers` column, which is the cheaper place to read it anyway.
- [x] Failed tab: expanding a failed unit is the fast way to the unit
      underneath that actually broke. Two throwaway units, the outer one
      wanting and ordered after an inner one that exits non-zero: both land on
      the tab, and unfolding the outer shows `app.slice` and `basic.target`
      `active` next to the inner unit `failed` — the cause picked out by state
      alone. The header follows the cursor here too: on the failed unit the
      Failed columns, on a dependency row `Relation / Active / Sub / Load`.
      Note that a unit whose _hard_ requirement fails never reaches the tab —
      its job is cancelled rather than failed, and only the inner unit is
      listed.
- [x] CLI parity: `nyd adapter systemd 'service:pipewire.service' ls --type
systemd:dep` and `… --type systemd:order` list the same rows, and
      `nyd adapter systemd 'dep:pipewire.service>basic.target' show` prints
      that one row.

## Typed columns — `kind: countdown` and `kind: bytes`

Both are view-only kinds: the adapter keeps sending the canonical value (an
RFC 3339 instant, a byte count) and the table engine renders it. `countdown`
is the mirror of `elapsed` and rides the same repaint pulse, so a countdown
cell must move without a reload.

- [x] systemd Timers: the `Left` column counts **down** and the digits change
      on their own, without pressing `r`. Watch a timer that is minutes away:
      `24min 13s` → `24min 12s`. Measured on a throwaway `OnCalendar=*:0/5`
      timer: three screen reads three seconds apart gave `17s`, `14s`, `11s`
      with no key pressed in between.
- [x] The same pulse moves the neighbouring `Ago` column (`kind: elapsed`) and
      a running tracking's duration in the Trackings tab — and it does so with
      **no tracking running**, which is the thing that used to be missing.
- [x] It stays quiet where nothing ticks: park on a tab whose level has
      neither kind (Tasks, Jira) and the screen must not repaint once a
      second. Watch the CPU of the process, not the screen.
- [x] The scale is two units, largest first, and a zero remainder is dropped:
      `1w 2d`, `2d 13h`, `5h 24min`, `13s` — never `5h 0min`, never `3s` worth
      of trailing noise on a weekly timer. Four throwaway timers at once read
      `24s`, `4min 41s`, `4d 13h` and `2w`. The last one is the proof of the
      dropped remainder: for that same timer `systemctl --user list-timers`
      prints `2 weeks 0 days`.
- [x] A **negative** countdown renders as `-2min`, not `0s` — but not stageable
      on a healthy systemd manager, so the proof comes from the two other ends
      of the same seam: `format_countdown_to` has a unit test for an instant
      ten minutes past (`-10min`, right-aligned), and the calendar's `In`
      column shows a negative value live for an appointment already running.
      The `Left` column reads the same function.
      Two ways to stage it on a timer both fail, and for different reasons.
      A timer firing every minute onto a service that runs for ten: while the
      triggered unit runs, systemd reports **no** next elapse at all
      (`NextElapseUSecRealtime=` empty, `systemctl --user list-timers` prints
      `-`), so the cell is blank rather than negative. A wide accuracy window
      (`AccuracySec=5min`, which systemd may spend anywhere inside): measured
      on a 20-second timer, the reported elapse never lags — it is future,
      then briefly empty while the unit runs, then the next future one. The
      overdue state stays a window of milliseconds between elapse and trigger.
- [x] Sorting: `Left` is not sortable by itself — sort on `Next` instead, and
      the order is the same. The sort menu (`c s`) on the Timers subtab lists
      `Name, Description, Active, Sub, Enabled, Next, Last, Unit, Result,
Persistent` — neither `Left` nor `Ago` is in it, which is the point:
      a column the engine computes has nothing to sort on. `Next` ascending
      runs soonest-first, and a timer with no next elapse sorts to the end.
- [x] Calendar: the `In` column counts down to the next appointment and ticks
      live; an event happening right now shows a negative value. No calendar
      adapter change was needed — if this works, the seam is in the right
      place.
- [x] systemd Services: `Mem` reads `95.4 MiB` / `1.2 GiB`, right-aligned, and
      a small unit reads a bare `512 B`.
- [x] The byte column is still a **number** underneath: a query
      `[mem, gt, 104857600]` narrows the list to units over 100 MiB, and
      sorting on `Mem` runs by size, not by the text of the rendered cell.
      Both measured: the query left exactly the three units above 100 MiB
      standing, and `Mem` descending runs `500 MiB … 1.1 MiB → 976 KiB →
648 KiB`, which no text sort produces. Descending also puts every unit
      with **no** value first — an absent value sorts to the end ascending,
      so it leads when the sort is reversed. That is the same trap the
      `startup` note in the query template warns about.

## systemd — the audit columns (phase 6a)

Four columns systemd does not hand over: `preset` and `drift` are read out of
the preset policy on disk, `shadows` out of the unit search path, `dropins` off
a loaded unit. Needs the systemd tab, Unit files subtab (`t u`).

- [x] `Preset` reads `enabled` / `disabled` / `ignored` on ordinary unit files
      and is **empty** where a preset cannot apply: pick a `static` row (no
      `[Install]` section), a `generated` one, a `transient` one — all blank,
      and `Drift` blank with them.
- [x] Cross-check the parser against the machine: query
      `[drift, =, should-enable]` in the `q` menu and compare the row count
      with
      `systemctl --user list-unit-files | awk '$2=="disabled" && $3=="enabled"' | wc -l`.
      The two numbers must be equal. Repeat with `should-disable` against
      `$2=="enabled" && $3=="disabled"`.
- [x] The count is allowed to be large. A distribution that ships no
      default-off preset leaves most units unmatched, and systemd's default
      for an unmatched unit is `enable` — so a long `should-enable` list is
      the policy's answer, not a bug. Confirm with
      `grep -r . /usr/lib/systemd/user-preset/` that there really is no
      `disable *` line.
- [x] `a p` on a row whose `Drift` is **empty** and which is enabled from the
      user's own directory answers "already matches its preset" — not
      "0 changes", and nothing in the row moves. Check with
      `find ~/.config/systemd/user -name '<unit>'` that the enable symlink is
      really there first.
- [x] The counter-case, and it is not a bug: a unit enabled from
      `/etc/systemd/user/<target>.wants/` also reads `enabled` with an empty
      `Drift`, and `a p` on it still reports a change — it writes a second
      symlink under `~/.config/systemd/user`, because user-level preset can
      only enable at user level. `systemctl --user preset <unit>` does the
      same. Measured on a throwaway unit whose file and `.wants` link both sat
      under `/etc/systemd/user`: the row read `enabled`, Origin `admin`, Drift
      blank, and `a p` answered `Enabled <unit> — the preset wants it on` with
      `+ ~/.config/systemd/user/default.target.wants/<unit>` under it. The row
      did **not** move afterwards — `ListUnitFiles` still reports the `/etc`
      file as the winner, so State, Origin and Drift all stay as they were,
      and the second symlink is visible only in the answer. Undo with `rm` of
      the new symlink and its `.wants` directory, then
      `systemctl --user daemon-reload`; `is-enabled` still says `enabled`
      afterwards, from `/etc`.
- [x] `a p` on a row reading `should-enable` asks for confirmation naming the
      unit, then answers `Enabled <unit> — the preset wants it on` with the
      written symlink on the line below it; after the reload the row's `State`
      is `enabled` and `Drift` is empty. Undo with
      `systemctl --user disable <unit>` if the unit was off on purpose.
- [x] `Shadows` is empty for nearly every row — that is the normal state. To
      see it work, copy an inert vendor unit into the user directory:
      `cp /usr/lib/systemd/user/<inert>.service ~/.config/systemd/user/` and
      `systemctl --user daemon-reload`. The row's `Origin` flips to `user` and
      `Shadows` names the `/usr/lib` path it now hides. Remove the copy and
      reload; the column goes quiet again.
- [x] Query `[shadows, has, /usr]` finds exactly that row while the copy is in
      place, and nothing once it is gone.
- [x] Services tab: `Drop-ins` is off by default — switch it on with `c c`.
      It is blank rather than `0` where nothing amends the unit, and a unit
      with a `<unit>.service.d/*.conf` drop-in shows the count.
      `[dropins, gt, 0]` narrows to those units without the column being
      visible at all; the paths themselves are on the Properties level
      (`DropInPaths`). Measured with two `.conf` files dropped on a throwaway
      unit: the column read `2` there and stayed blank on all forty-odd other
      rows, the query left that one row standing with the column switched off
      again, and `DropInPaths` on the Properties level named both files.
      Watch the numbering in `c c` while you work: switching a hidden column
      on moves it up into the visible block, so the entry under the cursor is
      not the one it was a moment ago.
- [x] Both `q` menus offer the audit queries as commented examples in the
      template — Services carries `[dropins, gt, 0]` and
      `[mem, gt, 104857600]`, Unit files `[drift, has, should]`,
      `[drift, =, should-disable]` and `[shadows, has, /usr]`. The audit is
      kept by the user, not declared in the YAML. **But `★` is not what keeps
      it:** a query is saved the moment it is applied — writing one in `Q` and
      saving answers `Query '<expr>' saved` and the expression is in the `q`
      list from then on. `★` marks which saved query the level _opens_ with
      (`ctrl+t`, and pressing it again clears the mark and answers
      `Default query cleared`).

## systemd — what a unit-file verb wrote, and where

All five file verbs report the paths the manager touched, not a count of them:
a headline, then one line per symlink — `+` written, `-` removed, `!` for
something systemd refused to do. The notification **bar** shows the whole
answer, headline and path lines together; the message **page** (`z l`, not
`f10`) collapses every entry to its headline and expands only the row under
the cursor, where the same lines reappear under a `│` gutter. Needs the
systemd tab,
Unit files subtab (`t u`), and a throwaway unit — put one in
`~/.config/systemd/user/` with an `[Install]` section and
`systemctl --user daemon-reload`.

- [x] `a e` on the throwaway answers `Enabled <unit>` and names the symlink it
      wrote under `~/.config/systemd/user/<target>.wants/` on the next line.
      `a d` answers `Disabled <unit>` and names the same path with a `-`.
      `ls` on that directory agrees both times. Note which verb asks first:
      `a e` writes straight away, `a d` puts up `Disable <unit>? It will not
come back on the next login. (y/n)` — the confirmation sits on the verb
      that takes something away.
- [x] Pressing the same verb twice keeps its old sentence: the second `a d`
      says `<unit> was already disabled` with no path lines under it, because
      nothing moved. It still asks for confirmation first — the manager is
      what decides there was nothing to do, so the question comes before the
      answer can be known.
- [x] The direction of `a p` is in the headline, and it is the half the user
      cannot know in advance: on a `should-enable` row it reads
      `Enabled <unit> — the preset wants it on`, on a `should-disable` row
      `Disabled <unit> — the preset wants it off`. A unit already in line still
      answers `already matches its preset`, with nothing under it. All four
      sentences confirmed. Staging the `should-disable` half needs a write
      under `/etc`, because a user-level preset is only read from
      `/etc/systemd/user-preset/`, `/run` and `/usr/lib` — never from
      `$XDG_CONFIG_HOME` — and this machine ships no `disable *` line, so
      without one every unmatched unit reads `should-enable`. A single
      `disable <unit>` line in `/etc/systemd/user-preset/00-*.preset` stages it
      for one throwaway unit and nothing else. **This found a bug, and it was
      the whole point of staging the half that looked redundant:** the
      `should-disable` press answered `<unit> has no [Install] section, so
there is nothing to enable` — on a unit whose `[Install]` section is
      right there, after removing its symlink correctly. `PresetUnitFiles`
      returns `carries_install_info = false` whenever the policy decided to
      **disable**, and `files()` read that flag as "no [Install] section" for
      every operation instead of for `enable` alone. So the whole disabling
      half of `a p` — the headline and the removed path with it — was
      unreachable, and the row changing to `disabled` under a sentence saying
      nothing had happened was the only hint. Fixed; both directions and both
      `already matches` cases then came back verbatim.
- [x] A refusal is never reported as the verb. Mask an inert vendor unit
      (`a m` on, say, a synth or a torrent daemon you do not run — it writes a
      `/dev/null` link into `~/.config/systemd/user`), then press `a p` on it:
      the answer is `The preset changed nothing for <unit>` with
      `! … — it is masked, so no symlink was written` under it, **not** an
      enable it never performed. `a e` on the same row is refused outright by
      the manager (`UnitMasked`), which is also the truth. Undo with `a u`,
      which answers `Unmasked <unit>` and names the link it removed. All four
      answers came back verbatim on `fluidsynth.service`. Two details worth
      having: masking asks first (`Nothing can start it again — not a
dependency, not you — until it is unmasked.`) while unmasking does not,
      and the refusal of `a e` is the manager's own sentence passed through —
      `Action 'enable': enabling <unit>: Unit <path> is masked` — not a
      rewrite of it.
- [x] A unit with no `[Install]` section keeps its own sentence: `a e` on a
      `static` row says there is nothing to enable because it is started by
      something else — no path lines, because none were written. Measured in
      full: `<unit> has no [Install] section, so there is nothing to enable —
it is started by something else, not at login`, and no confirmation
      either, because nothing was going to be written.

## systemd — the security level (phase 6b)

`systemd-analyze security` as a level: one row per check, the score as a column
on the list above it, and `e h` to write a fix. Needs the systemd tab. Do the
writing half on a throwaway unit, not on something you depend on.

Before any of the `e h` boxes below will do anything at all, the binding has to
say `type: edit`. An `InputSpec::Editor` action bound as the default
`type: node` is handed to `invoke_action` with no input and does nothing, and
says nothing either — which is how `e e`, `e f` and `e h` sat inert in the
systemd view while the adapter offered all three the whole time.

- [x] Services subtab (`t s`), any row, `H` — the Security level opens with one
      row per check (81 on systemd 261) and a `Status` of `ok`, `exposed` or
      `no-effect`, coloured green / amber / dim. The breadcrumb names the unit.
- [x] `Exposure` is **blank** on every `ok` row and carries a number on the
      exposed ones. Sort by it (`c s`): the column sorts numerically, not as
      text — `0.5` above `0.2`, and the blanks together at one end.
- [x] A query reaches this level. The `q` menu and the editor behind it come
      up with the Security template, `Q` opens the same one as an ad-hoc
      filter, and what is saved is run against the Security node rather than
      the pane's root — the level answered `unknown systemd column 'status'`
      over an empty table for as long as the query went to the root. The
      **Properties** level, which used to be worse than decorative (header
      keeping the child's columns over the root's rows, and neither `⌫` nor a
      subtab key nor a tab switch getting out), filters in place now and `⌫`
      leaves at the first press.
- [x] But the Properties template teaches an operator that matches nothing.
      `[name, like, Timeout]` — its own first example — returns an empty level
      under a cheerful `Query applied`, because `like` is the wildcard operator
      and wants them spelled out: `[name, like, "%Timeout%"]` returns the
      ten timeout properties, and so does `[name, has, Timeout]`. The same
      holds headless, so this is the template's fault and not the TUI's. The
      examples in both view files now say `has`, which is the operator that
      example actually wanted; the `[fragment, like, "/etc/%"]` ones were
      already correct.
- [x] `q` → `[status, =, exposed]` narrows to what is still open;
      `[status, "!=", exposed]` shows the passing rows **and** the `no-effect`
      one. There is exactly one of the latter on a user manager, `RemoveIPC=`
      — the check that cannot apply here at all. Its `Exposure` is blank and
      its `Fix` is too.
- [x] `[exposure, gte, 0.3]` returns only exposed rows without a word about the
      status. A passing check has no exposure rather than an exposure of zero,
      which is what makes the short query correct.
- [x] The `Fix` column is not a copy of `Check`. Find a group check —
      `CapabilityBoundingSet=~CAP_SET(UID|GID|PCAP)` or one of the `CAP_MAC_*`
      rows — and read its `Fix`: the capabilities are spelled out
      individually. That difference is the whole point of the column; the name
      in `Check` is a label systemd prints, and writing it into a unit file
      does nothing at all.
- [x] Services subtab: `c c` switches on the hidden `Exposure` column. Every
      loaded service has a score, most of them the same one. Cross-check a few
      against `systemd-analyze --user security` in a terminal — same units,
      same numbers — and note that the whole listing is no slower to load: the
      scores arrive from one call, not one per row.
- [x] `[exposure, lt, 9.0]` on the Services level returns exactly the units
      that are hardened at all. On a stock system that is a handful. Switch the
      hidden `Exposure` column on with `c c` afterwards and read the numbers:
      every one of them is under the bound, and nothing else is in the list.
- [x] Unit files subtab (`t u`), a `.service` row the manager has **never
      loaded** (`Origin` says where it lives; `systemctl --user is-active` says
      `inactive`), `H` — the level opens anyway. This is the one level that can
      ask the question about a unit with no D-Bus object, because the analysis
      reads the file.
- [x] Same subtab, a `.socket` or `.target` row, `H` — it refuses, in systemd's
      own words ("Unit … is not a service unit, refusing."). An empty table
      would have read as "nothing to find" instead of "wrong question".
- [x] Timers subtab (`t t`), any row, `H` — the level opens on the service the
      timer **triggers**, not on the timer. The proof is that the question
      cannot be asked about a timer at all: `systemd-analyze --user security`
      on a `.timer` refuses outright, so a level full of rows can only be the
      service — and the rows match the same command run on that service one for
      one, in order. Two things that look like confirmation are not: the
      breadcrumb still names the **timer**, and the `Id` column carries the
      **check's** id, not the analysed unit. If the machine has no user timers,
      write a pair with `n t` first and remove it afterwards.
- [x] `e h` on an exposed row of a throwaway unit opens the drop-in buffer with
      the unit's existing drop-in unchanged and, at the bottom, a comment
      naming the check and description followed by `[Service]` and the fix
      line. Leave without saving: nothing is written, and the row does not
      move. That is the read-only way to use the action.
- [x] Save it. The manager reloads, and the row's `Status` flips to `ok` with
      an empty `Exposure` — `r` if the level was open before the write. The
      unit's overall score on the Services level has dropped by that check's
      exposure (measured on a bare `sleep` unit: 9.4 → 9.2 for
      `KeyringMode=`).
- [x] **Fixed — accepting the prepared buffer verbatim used to read as a
      discard.** The editor recognised "the user walked away" by the buffer
      coming back byte-identical to the one it handed out, and that is exactly
      what a correct `e h` save looks like: the fix line is already typed, so
      there is nothing to change. The level said `Edit cancelled` and wrote
      nothing. The comparison was only ever a stand-in for a question we
      cannot ask a child process — but the builtin pane reports `:wq` and
      `:q!` as two different outcomes, so for it the answer was known and
      thrown away a moment later. It is now believed (`CommitIntent::Saved`),
      and the comparison is left to the editors that really do leave us
      guessing. Measured both ways on a throwaway `sleep` unit: `e h`, then
      `:wq` on the untouched buffer writes the drop-in and opens the apply
      picker; `e h`, then `:q!` still says `Edit cancelled` and leaves the
      file exactly as it was.
- [x] **Fixed and walked live.** The write landed, and then the picker that
      asks what to do about the running unit failed with
      `Action 'apply' not exposed by node`: `apply` was offered on
      `systemd:service`, `systemd:timer` and `systemd:unitfile`, and the row
      that was saved is a `systemd:security` one — so a harden of a running
      unit never asked whether to restart it. `edit::actions_for` now offers
      `apply` on the security level too, and only that one: a check row is not
      a place to open a unit file from. Walked in the TUI on a throwaway
      `sleep` unit, and all three entries of the picker do something
      different: `restart` answers `Restarting <unit> — done`, the main PID
      changes, `systemctl --user show -p KeyringMode` reads `private`, and the
      row flips to `ok` with an empty `Exposure`; `nothing` answers
      `<unit> keeps running the configuration it started with`, the PID does
      not move, and the drop-in on disk has grown the new stanza all the same;
      `reload-or-restart` answers `Reloading or restarting <unit> — done` and,
      since a `sleep` unit has nothing to reload, restarts it.
- [x] The aftermath of that last restart is not a bug in the action. The unit
      came back as `failed` with `218/CAPABILITIES` — an unprivileged user
      service cannot drop capabilities, so any `CapabilityBoundingSet=~…` line
      the security level offers is unusable there. The harden was written and
      applied exactly as asked; the kernel refused it. Worth knowing before
      picking a check to harden a **user** unit with.
- [x] **Fixed — a prepared buffer now opens where its new text is.** The
      built-in editor used to start every buffer on line 1, so the second and
      later `e h` of the same unit showed a header the user had already read
      with the appended stanza below the fold, and the action looked like a
      no-op. `EditorPrep` carries a `cursor_line` now, the systemd adapter
      points it at the end of the stanza it just appended, and the editor's own
      render pass scrolls the viewport to follow. Measured against a drop-in
      padded past the pane height: the buffer opens on line 20 of 46 with the
      cursor at 46:1 and the whole new block — comment, `[Service]`, directive
      — in view. Aiming at the stanza's _first_ line was tried first and is
      worse: the editor scrolls only as far as it must, so the block then
      starts on the bottom row with the directive still off screen. `e e` on
      the same unit still opens at 1:1, which is right for a buffer meant to be
      read from the top, and external editors are left alone on purpose — the
      command is the user's and `+N` is not a flag every editor has.
- [x] Do it a second time on another check. The buffer comes up with the first
      stanza already in it and the second appended below, each under its own
      `[Service]` heading — a repeated section header is fine, and systemd
      merges them. Both checks read `ok` afterwards, and the score has dropped
      twice (9.4 → 9.2 → 9.0).
- [x] `e h` on `RootDirectory=/RootImage=`, `User=/DynamicUser=` or
      `RemoveIPC=` writes **comments only** — a sentence saying why there is no
      single line, and no `[Service]` heading under it. Saving it changes
      nothing and the check stays as it was, which is the honest outcome for a
      check no directive settles.
- [x] The one conflict worth knowing: harden `ProtectClock=` and then look at
      `DeviceAllow=`. It stays `exposed`, and no ordering of the two fixes
      changes that — `ProtectClock=yes` implies `DeviceAllow=char-rtc r`.
      Not a gap in the fix table: harden `DeviceAllow=` as well and systemd
      spells the reason out in the row itself, "has a device ACL with some
      special devices: char-rtc:r", with the exposure down from 0.2 to 0.1 and
      the status still `exposed`.
- [x] Undo the whole session with `systemctl --user revert <unit>` (or delete
      the throwaway unit and `systemctl --user daemon-reload`) and confirm the
      level reads as it did at the start — the overall exposure is back at the
      number it opened with. The previous buffer versions are under
      `<XDG_DATA_HOME>/not_yet_done/systemd-backups/<unit>/` either way, one
      per save, and `revert` does not touch them.

## systemd — startup time and the memory peak (phase 6c)

The `Startup` column on the Services and Failed lists — what
`systemd-analyze blame` reports, read off the unit's own timestamps — plus the
hidden `Peak` column beside `Mem`. Needs the systemd tab. Read-only throughout;
a terminal beside the TUI is the whole apparatus.

- [x] Services subtab (`t s`): every row carries a `Startup` cell, right
      aligned, in units that fit the number — `103ms`, `5.24s`, `677us`,
      `1min 3s`. Never `0.103424`, and never a bare `00`.
- [x] Cross-check against `systemd-analyze --user blame` in a terminal. Every
      unit that command prints appears in the column with the same value, give
      or take the rounding each display does. The command's own top row is the
      easiest one to find: sort the column descending (`c s`, or click the
      header) and look past the empty cells.
- [x] `blame` prints fewer rows than the column has values, and that is
      correct. The extra ones read `0` — a `Type=simple` unit is active the
      moment it execs, so its span really is zero and `blame` simply omits it.
      `systemctl --user show -p Type <unit>` on one of them confirms the type.
- [x] A **blank** cell is a different statement from `0`. Find one
      (`[startup, is, not null]` will not help — see below; just look) and check
      it with `systemctl --user show -p InactiveExitTimestampMonotonic <unit>`:
      it reads `0`, i.e. the unit has never been started in this boot. The
      column says nothing rather than inventing a zero.
- [x] Sorting is numeric, not textual: `5.24s` sorts above `677us` and above
      `1min 3s` in the right places. In particular `1min 3s` outranks `59.9s` —
      if the column were sorting the rendered text it could not.
- [x] Descending sort opens with the blank rows. That is the app-wide rule for
      absent values and is not specific to this column; the query below is the
      way around it.
- [x] `q` → `[startup, gte, 0]` — only the units that have actually run. Paired
      with a descending sort this is the "slowest first" list. `[startup, gt, 1]`
      narrows to the ones over a second, which on a user manager is often
      **none at all** — and an empty list is the point of the check, not a
      failure: the comparison is in seconds, so a column held in microseconds
      would have matched every row instead. Pick a threshold that does bite
      (`[startup, gt, 0.02]`) and count the rows against the sorted column.
- [x] `[startup, is, null]` and `[startup, is, not null]` do not quietly match
      nothing — they are **rejected**, and the level says why in place of its
      rows — `'is' is not an operator, so 'startup' reads as a host predicate`,
      which takes exactly one argument. `[startup, ne, null]` is refused too
      (`unsupported rhs value: Null`). Not a regression to chase
      here; `[startup, gte, 0]` is the idiom, and a query that cannot be
      answered is better said out loud than answered with an empty list.
- [x] Failed subtab (`t f`): the column is there too, and it answers a
      different question — a unit that dies on the first exec shows a span near
      zero, one that hung until its timeout shows the timeout. If nothing has
      failed, `systemd-run --user --unit=nyd-smoke-fail /bin/false` gives you a
      row to look at, and `systemctl --user reset-failed nyd-smoke-fail`
      removes it again. The second half of the claim needs a unit that never
      reaches `active`, which a `Type=simple` one does the moment it execs — so
      add `--property=Type=oneshot --property=TimeoutStartSec=3` to a
      `systemd-run --user` of `/usr/bin/sleep 300`. It lands in the list reading
      `3.04s` beside the other one's `0`.
- [x] `c c` on the Services level switches on `Peak` next to `Mem`. It is a
      byte column like `Mem`, it is never smaller than `Mem` for a running
      unit, and it keeps its value after the unit's memory has dropped again —
      that is what makes it worth the column. Cross-check with
      `systemctl --user show -p MemoryPeak <unit>`.
- [x] `Peak` is blank for units that are not running, just as `Mem` is. Neither
      column invents a zero for a unit with no cgroup.
- [x] Timers subtab (`t t`) and Unit files subtab (`t u`) have **no** `Startup`
      column, and `c c` offers none. Unit files come from the file system and
      have no timestamps at all; the column belongs to the levels that read the
      manager.
- [x] Nothing got slower. The listing loads in the same time it did before this
      phase — both timestamps and `MemoryPeak` arrive in the property map the
      row was already fetching, so there is no extra call to pay for.
- [x] `o` (details pane) on a Services row shows `Startup` and `Mem peak` among
      the fields, with the same rendering as the column.

## Refinements / deferred tasks

Points that came up during smoke tests but do not belong to the refactor in
question. They are addressed in sessions of their own.

- ~~The action bar drops the `a Action ...` group on the systemd Unit files
  level while showing it on Services.~~ Gone — re-measured 2026-09-18 on both
  systemd tabs, at 200 and at 120 columns: the Unit files level lists
  `a Action ...` in the bar every time, and the popup behind it holds the ten
  file verbs. Nothing was done for it on purpose; the claim-based bar work is
  the likely cure. Left here struck through rather than deleted so the next
  reader knows it was checked, not forgotten.
- The validator (keymap.rs) does not know about the auto-numbering digits yet;
  in constellation mode, fixed `tab_*` bindings could show up as a phantom
  collision, or a view digit binding is not tracked as globally claimed. Low
  priority (digits as view action keys are rare).
- Persistence of the tab set switch: currently session-only (not written back
  into `tui.yaml`). Optional write-back if wanted.

## Sources

- Content actions plan: [`plan-content-actions-unification.md`](plan-content-actions-unification.md)
- EditSession refactor plan: [`plan-edit-session-refactor.md`](plan-edit-session-refactor.md)

## systemd — the system manager as a read-only tab (phase 7, stage 1)

The second systemd tab, pointed at the system bus. Needs
`docs/examples/views/systemd-system.yaml` installed as
`~/.config/not_yet_done/views/systemd-system.yaml` with two additions the
example file names in its header: `adapter.id: systemd-system`, and the tab
name in `tabs.order` in `tui.yaml`. Give it a key (`key: [", x"]` here) —
thirteenth in the order, so no autonumber digit is left for it.

The first seven boxes read only; none of them needs a password. The stage-2
boxes after them write, and are the ones that may put a polkit dialog on the
screen.

- [x] The tab is reachable: `, x` switches to it, and it appears in the tab bar
      with its own name — thirteen tabs need roughly 180 columns before the bar
      stops truncating, so check at a real width. `not-yet-done-tui --keymap , x` prints the
      `Switch to system` row. Leaving the tab out of `tabs.order` is the way to
      break exactly this while everything else keeps working — worth doing once
      to see the failure mode.
- [x] Services (`t s`) lists the **system** units, not the user ones: `sshd`,
      `NetworkManager`, `systemd-logind` — names that do not exist on the `, y`
      tab. Cross-check the count against `systemctl list-units --type=service`.
- [x] The typed columns are populated here too, from the system bus: `startup`,
      `mem`, `mem_peak`, `exposure`, and `fragment` paths under
      `/usr/lib/systemd/system/` rather than `~/.config/systemd/user/`.
- [x] `t u` reads the **system** preset policy, not the user one. Spot-check
      three rows against `systemctl is-enabled`: a `should-disable` row must be
      `enabled` on a machine whose `99-default.preset` says `disable *`, and a
      `should-enable` row must be named in `90-systemd.preset`. The failure this
      catches is the loud one — reading the wrong scope finds no policy at all,
      and no policy means "enable everything", so every disabled unit drifts.
- [x] The `shadows` column is answering the system question. Put a copy of a
      vendor unit in `/etc/systemd/system/`, refresh, and confirm the column
      names the `/usr/lib` file it hides — then remove it again. An empty column
      proves nothing here: the wrong scope is silently empty, not wrong.
      Measured with a copy of an inert timer-triggered vendor unit: with the
      copy in place `[shadows, has, /usr]` listed it first, `Path` read
      `/etc/systemd/system/<unit>` and `Shadows` the `/usr/lib` file; `r` after
      the `rm` dropped the row again. The query also answers on a machine
      nobody has touched — `default.target` in `/etc` shadows the `/usr/lib`
      one, and three `/run/systemd/generator/` units shadow theirs — which is
      the cheap proof that the **system** search path is being walked, since
      the generator directory exists in no user scope.
- [x] **The fourth field this level copied wrong, found the same way as the
      first three.** `Origin` was keyed `origin`; the adapter's column is
      `vendor`. A column key nothing answers renders as an empty column and
      says nothing — while the same name in a query is refused out loud
      (`unknown systemd column 'origin' — valid columns: name, state, path,
vendor, preset, drift, shadows`), which is how the typo was finally
      caught. The query template on this level named `origin` too. Both fixed.
      Diff a copied level against its original field by field; four of the
      seven differences this file had were silent.
- [x] **Not a bug — this level draws every column it is given.** The report
      said the last column was never drawn; it was two measuring mistakes
      stacked, both worth knowing. First, `nyd-tui sc` cuts every line at 150
      characters unless `-w` says otherwise, while the pane here is 200 wide —
      the last column sits at 191 and was clipped by the _reading_ tool, not by
      the table. Second, what was on screen was not the YAML's column set at
      all: an override left in the DB by an earlier session
      (`settings.content_columns:<tab>`, key `view:Unit files`) named `shadows`
      and not `path`, and an override decides the order as well as the set — so
      a `hidden: true` column was on display, `Path` was absent, and switching
      one column off looked like it swapped another. Re-measured with
      `sc -w 260`: the YAML default draws its six columns ending in `Path`, and
      with `Shadows` enabled too all seven draw, `Shadows` last at column 190.
      Two lessons for the next measurement — read a wide table with an explicit
      `-w`, and check a suspect level against its persisted override before
      reading the layout code.
- [x] `a` on a service offers the runtime verbs (start, stop, restart, reload,
      reset-failed, kill, freeze) and the file verbs that switch a unit on or
      off (enable, enable-now, disable, disable-now, preset) — but **no** mask
      or unmask, and no `e`-keys either. Compare side by side with `a` on the
      `, y` tab, which offers all of them. The same split holds on Timers and
      on Unit files.
- [x] The read keys all work: `P` properties, `J` journal, `H` security, `D`
      ordering, `r` refresh, `a j` follow the journal in a terminal. The
      journal needs membership in `systemd-journal` or `wheel`; without it the
      level is empty rather than broken.
- [x] The failed list (`t f`) and the timers list (`t t`) hold the system's
      own — `systemctl --failed` and `systemctl list-timers` are the
      cross-checks. Unlike the user manager, this machine does have system
      timers, so `t t` is the place to walk the timer columns. This one **found
      three bugs**, all of them a column or a query that is silently empty
      rather than wrong: the Failed subtab carried its filter under `template:`
      instead of `default:` and so listed every service; the `Left` column had
      no `countdown_to: next`; and `Triggers` asked for a `triggers` key the
      adapter does not have (it is `unit`). A copy of a level is worth diffing
      against its original field by field — none of the three raises a word.
- [x] Both tabs are live at once and do not interfere: switch `, y` ↔ `, x`
      repeatedly, refresh each, and confirm neither list leaks a unit from the
      other manager. A name that exists on both (`dbus.socket`) is the sharpest
      test — it must show the manager's own state on each tab.

### The writes (phase 7, stage 2)

A polkit dialog for `org.freedesktop.systemd1.manage-units` is
`auth_admin_keep` for an active session: expect to be asked **once**, and not
again for a while. So test the dialog first, before the cache is warm — after
that a verb running without a prompt is correct, not a skipped check.

**What "for a while" actually means, measured.** `auth_admin_keep` does not
grant the _session_, it grants the **calling process**, and the grant lives
five minutes. `pkcheck --list-temp` prints it with the subject attached:

    authorization id: tmpauthz0
    action:           org.freedesktop.systemd1.manage-units
    subject:          unix-process:39817 (not-yet-done-tui)
    obtained:         Fri 07:07:52     expires: Fri 07:12:51

Three consequences, all of which cost time before they were understood. A
second process gets its own dialog, so the same verb run through the CLI asks
again while the tab is still warm — that is correct, not a regression. The
warm window closes by itself after five minutes, so a long measuring session
keeps going cold underneath. And `pkcheck --revoke-temp` empties it on demand,
which makes the "log out and back in" advice below unnecessary: one command
puts every box on this page back into its cold-session precondition.

**Do not probe the cache with `pkcheck --action-id … --process $$`.** It
answers for _your shell_, which is a different subject than the TUI, so it
reports "authentication required" while the tab writes without a prompt. The
only honest probe is `pkcheck --list-temp`, and the only honest proof that a
dialog really appeared is `polkit-agent-helper` in the system journal.

- [x] `a r` on a harmless system timer (`man-db.timer`, `logrotate.timer`)
      restarts it and the notification reports the outcome — "Restarting
      man-db.timer — done", not "sent". `systemctl status man-db.timer`
      confirms the new start timestamp. Measured three times on
      `man-db.timer`; the notification page (`z l`) carries all three as
      "Restarting man-db.timer — done", and the journal shows the
      stop/start pair at the same second each time. The `Next` and `Left`
      columns move on the following refresh, which is the cheaper check of
      the two — this timer has a randomised delay, so `Next` lands somewhere
      new every time rather than on a predictable value.
- [x] The dialog appears on the first write of a fresh session, and the verb
      runs after it is answered. To get a fresh one, `pkcheck --revoke-temp`
      — logging out is not needed, see the note above. Measured: with nothing
      cached, `a r` put the banner "Restart man-db.timer… (6s/120s)" on the
      pane and the dialog on the screen; the journal brackets it exactly
      ("Starting Authorization Manager Agent Helper" at 07:07:27, "Finished"
      at 07:07:51), and the unit restarted in the same second the helper
      finished. The immediately following `a r` ran with **no** dialog and no
      helper at all — `auth_admin_keep` doing its job.
- [x] **Dismissing** the dialog is reported as an ordinary sentence, not as a
      red adapter error: the notification says the write was not authorised and
      nothing happened. The unit's row is unchanged. Measured on
      `man-db.timer`: "restarting man-db.timer was not authorised — the request
      was dismissed or refused". The row is unchanged in the literal sense —
      the unit's `ActiveEnterTimestamp` still read 07:58:11, the last
      _authorised_ restart, after both a refused attempt at 07:59:25 and this
      one at 08:00:28.

      Getting there needed a trick worth writing down, because waiting for a
      human to press Cancel is not something a measuring session can rely on.
      `pkttyagent --process $$` registers a **textual** polkit agent for one
      process, which takes the prompt instead of the desktop agent — no dialog
      appears on screen at all. It needs a controlling terminal, so run the
      whole thing under `script -qec … /dev/null`, and register before
      `exec`ing the write so the pid the agent was registered for is still the
      pid that asks. Then:

      - **unanswered** — feed the pty nothing. After 25 s the write comes back
        with the sentence from the timeout box above, verbatim and live.
      - **dismissed** — `pkill -x pkttyagent` while the prompt is up. polkit
        treats a vanished agent as a cancelled one and answers `AccessDenied`,
        which is the same path a Cancel press takes. (`-x`, not `-f`: `-f`
        matches the pattern inside your own command line and kills the shell
        that issued it. Sending `^C` down the pty is no good either — SIGINT
        reaches the write, not just the prompt, and the process dies at 130
        before it can print anything.)

      **This costs faillock entries.** Every unanswered or cancelled prompt is
      a failed login for `pam_faillock`; with the shipped `deny=3` the third
      one locks the account for `unlock_time` (600 s here), which locks
      `sudo` too, since both go through `system-auth`. `faillock --user <you>`
      lists them and the lock expires on its own; resetting it early needs
      root, which is exactly what you have just locked yourself out of. Budget
      two probes per ten minutes, or raise `deny` for the duration.

- [x] A protected system unit refuses _before_ any dialog: `a x` on
      `systemd-journald.service` says it is on the protection list and that it
      holds up **the machine** — the user tab's wording says "the session".
      No password can override that; `unprotect:` in the adapter config can.
      Measured with a cold polkit cache, which is what makes it a real
      measurement: `pkcheck --action-id org.freedesktop.systemd1.manage-units`
      still wanted authentication, and the refusal came anyway, instantly and
      without a dialog — "Action 'stop': permission denied: Stop refused:
      systemd-journald.service is on the protection list — it holds up the
      machine." The user tab's `-.slice` says "the session" in the same
      sentence. The list is consulted before the bus call, so polkit never
      hears about it.
- [x] `sshd.service` and `NetworkManager.service` are deliberately **not**
      protected. Confirm `a` offers the disruptive verbs on them — and then do
      not press it over SSH. Measured without stopping either, which is the
      point: the `a` popup on system Services lists all fourteen verbs
      (`a D` disable and stop, `a E` enable and start, `a L` reload or
      restart, `a d`, `a e`, `a f`, `a j`, `a k`, `a l`, `a p`, `a r`, `a s`,
      `a x`, `a z`), and `reset-failed` — harmless, but routed through the
      same protection check — went through on both units rather than coming
      back with the refusal `systemd-journald.service` gets. `protect.rs`
      names both in a comment explaining why they are absent.
- [x] The CLI agrees with the tab on both roads:
      `nyd adapter systemd-system:service <id> start` works, and
      `nyd adapter systemd-system:service <id> mask` reports no such action.
      `nyd adapter systemd-system:service help --full` lists the runtime verbs
      and the file verbs, and neither `mask` nor `unmask`. All three measured.
      The id needs its level prefix — `service:man-db.service`, not the bare
      unit name, which otherwise answers "unknown systemd id" and reads like a
      missing unit. `mask` and `unmask` both come back
      "no action 'mask' on 'service:man-db.service' (available: start, stop,
      restart, reload, reload-or-restart, enable, enable-now, disable,
      disable-now, preset, reset-failed, kill, freeze, follow, …)" — the
      refusal lists what there is, which is what makes it useful rather than
      merely correct.
- [x] The flag is what carries it: run the same call through `gdbus`, which
      does not set it, and watch it come back
      `org.freedesktop.DBus.Error.InteractiveAuthorizationRequired` while the
      adapter's own call succeeds. Measured with `RestartUnit` on
      `man-db.timer`: `gdbus` was refused in the same minute the tab restarted
      the same unit. The sharper reading is in the journal — **no**
      `polkit-agent-helper` runs for the `gdbus` call at all. It is not that
      polkit said no; it is that the manager never asked, because the caller
      did not say it was willing to wait for a human.
- [x] A write that waits does not trip the read deadline — but it does trip a
      shorter one that is not ours. With a dialog on screen, leave it
      unanswered for more than ten seconds before answering: the verb must
      still run. It does; a dialog answered after 24 s restarted its unit
      normally, so the ten-second read deadline plainly does not apply to a
      write that is waiting on a human.

      The other end of the box, "leave it for five minutes", turned out to be
      unreachable, and finding out why is what this box is worth. A dialog
      answered at about 25 s used to come back as a red adapter error —
      "Action 'preset': presetting pamac-cleancache.timer: **Method call timed
      out**" — with the write lost and the row unchanged, while the pane's own
      banner was still counting up towards 120 s. Two things were tangled
      there, and only one of them was ours.

      The **ceiling** is not ours, and that is now measured rather than
      argued. With the dialog deliberately left untouched:

      - `systemctl restart man-db.timer` — 25.01 s, then "Failed to restart
        man-db.timer: Die Wartezeit für die Verbindung ist abgelaufen".
      - `busctl call … Manager RestartUnit ss man-db.timer replace` — 25.00 s,
        then "Call failed: Connection timed out".

      No adapter, no zbus, no configuration of ours anywhere in either road.
      systemd asks polkit on the caller's behalf over sd-bus, whose default
      reply timeout is 25 seconds; when it expires, sd-bus synthesises
      `org.freedesktop.DBus.Error.NoReply` carrying the string "Method call
      timed out" (all three strings are in `libsystemd.so.0`, and `busctl`
      merely prints the `ETIMEDOUT` it maps to). The journal shows the other
      side of the same moment: polkitd logs the operator as having **FAILED**
      to authenticate, because the helper was torn down under it. So
      `auth_timeout` — `DEFAULT_AUTH_TIMEOUT_SECS = 300`, "minutes rather than
      seconds" — can never fire on this path, and the five-minute half of this
      box cannot be measured at all. Both `bus.rs` and `config.rs` now say so
      where a reader will meet the knob.

      What **was** ours is the sentence, and it is fixed. `write_error` turns
      `InteractiveAuthorizationRequired` and `AccessDenied` into plain
      language, on the principle that declining a password is a decision and
      not an adapter error; a timeout while the dialog is open is the same
      kind of event and used to fall through into raw transport text. It now
      has its own arm — `NoReply` and `Timeout` together — saying the dialog
      went unanswered for the 25 seconds systemd waits, that nothing changed,
      and to run it again.

      That sentence is covered twice. As a test, because a
      `zbus::Error::MethodError` cannot be constructed without a `Message`:
      the name-to-sentence half is split out as `write_error_named` and tested
      there (`bus::tests`, three cases). And live, on `man-db.timer`, using
      the textual-agent trick described under the dismissal box above — the
      prompt was left alone and 25 seconds later the write came back
      "restarting man-db.timer was dropped — the authentication dialog went
      unanswered for 25 seconds, which is as long as systemd waits. Nothing
      changed; run it again and answer sooner." No raw transport text
      anywhere in it.

- [x] `a e` / `a d` / `a p` are offered on Services, Failed, Timers and Unit
      files of the system tab, and `a m` / `a u` are not — the action list shows
      no Mask entry there, while the user tab still has one. All four subtabs
      read off the `a` popup: every one carries `a e` enable, `a d` disable and
      `a p` apply preset, plus `a D` / `a E` for the two-in-one verbs, and not
      one of them lists mask or unmask. The same popup on `, y` Services does
      list `a m` mask and `a u` unmask, which is what makes the absence a
      policy rather than an oversight.
- [x] The prompt is the system one, not the session one. `a d` on the system tab
      names **the next boot** and says "for anyone"; the same verb on the user
      tab names the next login. Both name the unit. Measured side by side —
      system: "Disable accounts-daemon.service on this machine? It will not
      start at the next boot — for anyone, not only for you. (y/n)"; user:
      "Disable at-spi-dbus-bus.service? It will not come back on the next
      login. (y/n)". Both were answered `n`, which is itself worth doing once:
      the pane logs a plain "Cancelled" rather than an error.
- [x] `a e` asks on the system tab and does **not** ask on the user tab. That is
      the same verb, deliberately: enabling for yourself is cheap and legible,
      enabling for the machine is a decision. Measured: on the system tab
      `a e` put up "Enable accounts-daemon.service on this machine? It starts
      on every boot from now on, for everyone who uses it. (y/n)"; on the user
      tab the same key produced no prompt at all and went straight to its
      result.
- [x] **One** dialog on a cold session, not two — the box asked for the wrong
      number. A file verb is two polkit actions, the symlinks
      (`manage-unit-files`) and the reload (`reload-daemon`), each
      `auth_admin_keep`, so two dialogs is the reasonable guess. Measured on a
      cold cache (`pkcheck --revoke-temp`, not a logout): `disable` on
      `pamac-cleancache.timer` put up exactly one dialog — one
      `polkit-agent-helper` instance in the journal — removed the symlink and
      reported "Disabled pamac-cleancache.timer".

      The reason is in the policy, not in the adapter: `pkaction --verbose`
      shows `manage-unit-files` carrying
      `org.freedesktop.policykit.imply -> org.freedesktop.systemd1.reload-daemon
      org.freedesktop.systemd1.manage-units`. Authorising the file change
      grants the reload and the runtime verbs with it, so the second action
      never reaches a human. Worth knowing in both directions: the count is a
      property of systemd's shipped policy, and a machine that overrides it
      would see two.

- [x] Dismissing the dialog is an ordinary sentence, not a red error, and the
      row is unchanged. Measured on a file verb, `disable` on
      `pamac-cleancache.timer`, with the dialog dismissed rather than answered:

      ```
      disabling pamac-cleancache.timer was not authorised — the request was
      dismissed or refused
      ```

      That is the whole of it — one sentence, no D-Bus name, no transport
      text, and no error styling of ours in the capture (the only red in it
      belongs to the textual agent's own AUTHENTICATING banner). The row did
      not move: `unitfile:pamac-cleancache.timer show` still reads
      `State enabled`, `Preset disabled`, `Drift should-disable`, and the
      symlink under `timers.target.wants` still carries its old timestamp. The
      journal confirms which path was taken — polkitd logs the operator as
      having FAILED to authenticate for `manage-unit-files` — so this is the
      `AccessDenied` arm of `write_error`, the same one `bus::tests` covers.

      Dismissing it needed no human, by the same trick as the timeout box
      above: register a textual agent for the writing process
      (`pkttyagent --process $$` inside a `script -qec … /dev/null` wrapper,
      then `exec` the write so the pid stays the one the agent was registered
      for), and `pkill -x pkttyagent` while the prompt is up. polkit treats a
      vanished agent exactly like a cancelled one. Note the cost: that is a
      failed login, and three of them inside `fail_interval` lock the account
      through `pam_faillock` — `sudo` included. Budget two probes per ten
      minutes, or raise `deny` for the duration.

- [x] A verb whose work was already done still reports honestly: `a e` on an
      already-enabled unit says it was already enabled rather than claiming to
      have changed something. Measured on `pamac-cleancache.timer`, which was
      already `enabled`: "pamac-cleancache.timer was already enabled", no
      symlink line under it, and `systemctl is-enabled` unchanged. The dialog
      still appears — the authorisation is asked for and spent before systemd
      discovers there is nothing to do, the same order the no-`[Install]` box
      further down describes.
- [x] A unit with no `[Install]` section (`dbus.service`) says so, and on the
      system tab the sentence ends "not at **boot**" — the user tab says "not at
      login". Both halves measured, on other units: `dbus.service` is an alias
      for `dbus-broker.service` on this machine and the level answers "no
      loaded unit dbus.service", which is correct and useless for this box —
      pick anything the Enabled column calls `static`. User tab,
      `at-spi-dbus-bus.service`: "has no [Install] section, so there is
      nothing to enable — it is started by something else, not at login".
      System manager, `logrotate.service`: the same sentence ending "not at
      boot", and `systemctl is-enabled` still says `static` afterwards.

      One thing this box shows that the sentence does not: the refusal comes
      from **systemd**, after polkit, not from a pre-check in the adapter. The
      dialog appears first and the authorisation is spent before anything
      discovers there was nothing to do.

- [x] `a p` on a unit the Preset column marks `should-disable` disables it, the
      Drift column clears, and `systemctl is-enabled` agrees. Put it back with
      `a e` afterwards. Measured end to end on `pamac-cleancache.timer`
      (`State` enabled, `Preset` disabled, so `Drift` says `should-disable`):
      the prompt reads "Apply the preset policy to pamac-cleancache.timer on
      this machine? It is enabled or disabled to match what the distribution
      ships — the Preset column says which — and that holds from the next
      boot"; the verb answered "Disabled pamac-cleancache.timer — the preset
      wants it off" and named the symlink it removed; the row afterwards read
      `State disabled`, `Preset disabled`, **`Drift` empty**; and
      `systemctl is-enabled` said `disabled`. `a e` put all three back,
      `should-disable` included.

      Pick the candidate from the Unit files level rather than by guessing; a
      timer whose preset disagrees with its state is both harmless and
      reversible, which most `should-disable` rows on a real machine are not.

- [x] The protection list covers the file verbs too, and refuses before any
      dialog: `a d` on `dbus.socket` (system tab) says it holds up the machine.
      The same now holds on the **user** tab for `dbus.socket` there — that is
      new in this stage, and it is the one behaviour change outside the system
      tab. Both measured, and the two sentences differ in exactly the one word
      they should: "Disable refused: dbus.socket is on the protection list — it
      holds up **the machine**. Lift it with unprotect: in the adapter config,
      or use systemctl." against "…it holds up **the session**. …" No dialog
      appeared for either, and no `polkit-agent-helper` ran. Note the address:
      `dbus.socket` lives on the Unit files level, so it is
      `unitfile:dbus.socket` — there is no `socket` level to aim at.
- [x] The flag carries the file verbs as well: run
      `gdbus call --system --dest org.freedesktop.systemd1 --object-path /org/freedesktop/systemd1 --method org.freedesktop.systemd1.Manager.EnableUnitFiles '["<unit>"]' false false`
      and watch it refuse with `InteractiveAuthorizationRequired` while the same
      verb through the adapter succeeds. Measured with
      `avahi-dnsconfd.service`: refused exactly as the runtime verb is, which
      is the point — the flag is set once, in `Bus::write`, for every
      privileged call the adapter makes, so the file verbs inherit it rather
      than each arranging it for themselves.

## systemd — the critical chain as a level (phase 7, stage 4)

What a unit's start waited for, one hop per row, on `C` under Services, Failed
and Timers of both systemd tabs. The adapter computes the walk from unit
timestamps rather than parsing `systemd-analyze critical-chain`, so the point
of most of these boxes is the cross-check against that command — and the
places where the two deliberately disagree. A terminal beside the TUI is the
whole apparatus for all but the last four boxes, which need one throwaway user
service to act on — the level itself is not read-only.

- [x] System tab, Services subtab, a service that starts during boot
      (`sshd.service`, `polkit.service`, `systemd-logind.service`): `C` opens a
      list whose unit column, top to bottom, is exactly the tree
      `systemd-analyze critical-chain <unit>` draws — same units, same order.
      Verified for eight units through
      `nyd adapter systemd-system:service:chain 'service:<unit>' ls`.
- [x] The numbers match too: `At` is what the tree prints after `@` and `Took`
      is what it prints after `+`, give or take the rounding each display does.
      Checked over every running service of both managers.
- [x] The **first row has an `At` and the tree does not.** `systemd-analyze`
      prints the unit you asked about through a different code path than its
      children and that path drops the timestamp — `sshd.service +38ms`, while
      every line under it gets `@6.538s`. The level's first row carries both.
- [x] **Sorting a drilled-in level sorts that level.** `S` and the column's
      letter, and `c s` and the menu, both build their offer from the chain
      level's own six columns, and both reorder the chain's own rows. Measured
      on a system-tab chain of eight hops whose most expensive one cost 4.37s
      at depth 6: `Took` descending lifts it to row 0, ahead of the 132ms unit
      the chain was asked about, and the header reads `Took ▼`. A second
      column stacks rather than replaces — on a three-hop user chain, `At`
      ascending on top of `Took` descending reads `Took ▼₁ At ▲₂` and breaks
      the two zero-`Took` rows by timestamp. The sort
      belongs to the level: `h` back out and the Services list still carries
      its own `Unit ▲`, drill in again and the chain is back in `Depth` order
      with the sort forgotten. It is deliberately not persisted either — a
      drilled level's sort names a column the root does not have. This used to
      answer by replacing the rows with the _root_ level's, drawn against the
      chain's columns so that everything but `Description` came out blank.
- [x] `Depth` is the level's default sort — open it fresh and row 0 is the unit
      you asked about, not whatever sorts first alphabetically. Confirmed on
      both managers: `-.slice` and `app.slice` would head an alphabetical list
      and sit last here. The sort marker on the header is elided to `Depth…` —
      `fixed(6)` leaves no room for it — which is cosmetic, but it is also the
      only place the default sort is visible at all.
- [x] A unit that has **never started this boot** gives exactly one row: itself,
      with `At` and `Took` blank and `Origin` empty. There is no chain, and the
      level says so rather than inventing one. `getty@tty1.service` on the
      system tab is one if a display manager has tty1; confirm with
      `systemctl show <unit> -p ActiveEnterTimestampMonotonic` reading `0`.
      Note that `systemd-analyze` answers the same question with a full tree
      under a blank root line.
- [x] `Origin` on the **system** tab reads `after` in the warning colour on
      row 0, while every hop below says `startup` in ordinary text. No restart
      is needed to find a subject:
      `systemctl show '*.service' -p ActiveEnterTimestampMonotonic` names the
      services that came up minutes into the uptime. The critical-chain command
      on the same unit prints the identical tree, numbers included, and says
      nothing at all about the unit having started long after the boot it is
      drawn into.
- [x] `Origin` on the **user** tab is `after` on most chains, dimmed rather
      than yellow, and that is correct rather than a fault: this manager
      finishes its startup in under 200 ms, so anything started from the
      session or activated on demand by D-Bus is legitimately outside the
      window. 22 of 28 running user services were in this state when the level
      was built.
- [x] The user chains are **short** — half a dozen rows, ending at `-.slice`,
      with no service on them. Also an answer rather than a defect: a user
      manager's whole startup is slices, sockets and targets, and the services
      of a session are started by the session.
- [x] Where the two disagree on the **system** manager, ours is the one that
      can be checked. Under `local-fs.target`, `systemd-analyze` prints a
      `/run` mount that came up five seconds _after_ the target it is shown as
      having held up; the level picks the mount that was in place when the
      target became active. Compare the two `ActiveEnterTimestampMonotonic`
      values against `local-fs.target`'s own.
- [x] A **timer's** chain is the timer's own, not that of the service it
      triggers — unlike the security level one row above it, which redirects.
      `C` on a timer row, and `systemd-analyze critical-chain <timer>.timer`
      agrees.
- [x] **The runtime verbs reach a chain row.** They used not to: the level's
      `actions:` block was one line, `refresh` on `r`, while `--keymap` listed
      `restart`, `enable`, `stop` and the rest under the chain scope in the
      actions _without_ a binding, so `a r` on the row with the biggest `Took`
      did nothing at all. The level now carries the same eight keys the
      ordering level has — `a s` start, `a x` stop, `a r` restart, `a e`
      enable, `a d` disable, `a m` mask, `a u` unmask, `a p` preset — and the
      `a` menu on the level lists exactly those eight. All eight measured from
      the row 0 of a throwaway user service's own chain: `a r` moves both
      `ActiveEnterTimestamp` and the main PID, `a x` asks its question first
      and leaves `ActiveState=inactive`, `a s` brings it back, `a e` names the
      `default.target.wants` symlink it wrote and `a d` the one it removed,
      `a m` / `a u` flip `UnitFileState` between `masked` and `disabled`, and
      `a p` answers "the preset wants it on". `enable-now` and `disable-now`,
      which the adapter also offers on a `systemd:chain` node, stay unbound on
      purpose: they are two decisions in one keystroke, and the ordering level
      makes the same cut.
- [x] The **system** tab's chain level binds six of those eight, and that is
      the file's own policy rather than a level that got less: `mask` and
      `unmask` are not offered on that manager anywhere — the view file's
      header says why — and the `a` menu on a system chain lists `a d`, `a e`,
      `a p`, `a r`, `a s`, `a x` and nothing else. No other difference between
      the tabs: the chain level is not read-only on either.
- [x] The verb takes the unit **under the cursor**, not the unit the chain was
      asked about, and the adapter's `protect:` list reaches this level like
      any other. `a x` on the `-.slice` row at the foot of a user chain is
      refused outright — "on the protection list — it holds up the session",
      no question asked and no verb sent — and so is `a x` on the
      `basic.target` row of a system chain, which is the same refusal before
      polkit is ever consulted.
- [x] Two refusals worth recognising, neither of them ours. Stopping a unit
      from its own chain can empty the level: a unit with nothing referencing
      it is unloaded the moment it goes inactive, the next fetch answers
      `no loaded unit <name>`, and the level is left with a header and no rows
      — enable the unit, or reach it from a chain it is not the root of, and
      the row stays. And `a m` on a unit whose fragment already lives in
      `$XDG_CONFIG_HOME/systemd/user` reports
      `File '…/<unit>' already exists`, because that is exactly where the mask
      symlink would go; `systemctl --user mask` prints the same sentence
      character for character.
- [x] **The chain level's query is offered, written and run on the level.**
      `q` opens on the level and `+new` opens the level's _own_ template, the
      one naming `unit, depth, at, took, origin, description`; `Q` opens the
      same template as an ad-hoc filter, where it used to be a silent no-op —
      claimed only while the nav stack was empty, though `--keymap` listed it
      in the chain scope all along. `[took, gt, 1]` on the eight-hop chain
      above leaves exactly the one hop that cost over a second, and
      `[origin, =, after]` on a user chain drops the `startup` row: breadcrumb
      unchanged, `Query applied`, and an `r` refresh keeps both the filter and
      the sort instead of throwing them away.
- [x] Stepping out and back in is what clears an ad-hoc `Q` filter, and on a
      level with no saved queries it is the only thing that does. Saving an
      empty buffer answers `Cancelled (empty query)` and leaves the previous
      filter in force, and the `q` list has no "(none)" entry to pick — it is
      empty until something is saved. `⌫` then `C` gives the unfiltered chain
      back in `Depth` order, which is the escape hatch worth knowing.
- [x] Unit files subtab: **no** `C`, on either tab. `--keymap` lists 21
      bindings for the user tab's Unit files scope and 13 for the system tab's,
      and `C` is in neither; the view file says why where the binding would
      have been — a unit the manager never loaded has no timestamps, so the
      adapter does not offer the level under a unit file at all.
- [x] Device rows render: the chain of a service that waits on an encrypted
      volume ends in a `dev-disk-by\x2duuid-….device` row with every backslash
      escape intact, on one line, and `systemd-analyze` prints the same name
      character for character. The `flex(3)` unit column has room for it at 200
      columns.

## systemd — failed units: the level and the startup report (phase 6d)

The `systemd:failed` level, which covers every unit type rather than only
services, and the `connected` hook that reports the failed set once when an
instance connects. The level is declared by the adapter and by no view, so it is
addressed from the CLI; the hook is what the TUI shows. The apparatus is one
throwaway unit that fails on purpose:

```sh
systemd-run --user --unit=nyd-hook-probe.service /bin/false   # make one fail
systemctl --user reset-failed nyd-hook-probe.service          # clean up
```

- [x] With the probe failing, `nyd adapter systemd ls` prints
      `systemd: 1 user unit failed: nyd-hook-probe.service` — and prints it on
      **stderr**. Redirect the two streams into separate files to check it: the
      table is alone on stdout, the hook line is on stderr beside the progress
      line. A caller that pipes `ls` must not get the remark in its data.
- [x] `nyd adapter systemd ls -t systemd:failed` lists the probe with all six
      columns. `kind` says `service`, `load` says `loaded`, `sub` says `failed`,
      and `since` is when the unit entered that state — not when it last came
      up. Cross-check with
      `systemctl --user show -p StateChangeTimestamp nyd-hook-probe.service`.
- [x] `nyd adapter systemd:failed 'failed:nyd-hook-probe.service' reset-failed`
      answers `Cleared the failed state of nyd-hook-probe.service`. The control
      verbs act on a unit name, and the `failed:` id carries the whole name, so
      they work on this level with nothing of their own. The level is empty
      afterwards and `systemctl --user --failed` prints nothing.
- [x] With nothing failing, the hook says **nothing at all** — no "all good"
      line on either stream. A startup notice that speaks every day is one its
      reader learns to dismiss.
- [x] The system instance answers for its own manager only: with a failed
      _user_ unit present, `nyd adapter systemd-system ls` stays silent and
      `-t systemd:failed` there reports `(no rows)`.
- [x] A failed **non-service** unit is the whole reason the level exists. A user
      manager serves no `.mount` units, so the cheapest break is a socket: one
      whose `ListenStream` is a privileged port, _with_ the companion service it
      names — without that service the socket refuses before it ever binds and
      lands back in `inactive`, not in `failed`. It appears on the level with
      `kind: socket` and is named in the startup report. It does _not_ appear on
      the `Failed` subtab, nor anywhere on the Services level, which carries no
      `.socket` row at all — the limitation recorded in
      [the plan](plan-systemd-adapter.md#phase-6d--the-ambient-half).
- [x] TUI, with something failing before launch: the report lands in the
      notification centre as a normal notice (`●`, not `✖`), newest first, and
      the notification bar shows it on the way in. Before this phase the hook
      could only reach stderr, which is behind the alternate screen — so a hook
      that spoke said nothing. The page is on `z l`, not `f10`: it lives in the
      `z` which-key group.
- [x] TUI, both managers failing at once: two notices, one per instance, each
      naming its own manager (`1 user unit failed` / `1 system unit failed`).
      That is the point of the wording, not a duplicate. Note the notice text
      carries no instance prefix — the manager _is_ the distinguishing word.
- [x] Past five names the rest is counted, not printed: with six or more units
      failing the line reads `… and N more`. Six probes
      (`nyd-hook-probe-1` … `-6`) are the cheapest way to see it.
- [x] A binding that cannot run reports as an **error** notice naming the
      instance, the hook and the action — point a `connected` binding at an
      action id that does not exist and check the wording. A throttled or
      skipped binding stays quiet by contrast; only a failure is worth a
      colour. This one **found a bug**: the manager node answered any unknown
      action with `Noop`, so a typo in `run:` was indistinguishable from a
      report that had nothing to say. It now refuses, the way the node's
      `prepare` and `execute` always did.

## The filter language — a value is text unless it is marked

`rowsieve` used to read any right-hand value shaped like `.word` or
`word.word` as a column reference. Nothing in the shipped views ever used
that, but every value with a dot in it — a unit name, a host name, a version
— fell into it, and a reference to a column that does not exist matches
nothing without a word. The marker is now explicit: a **leading dot** names a
column, everything else is text.

- [x] A dotted value is the value.
      `nyd adapter systemd-system ls -q 'query: [name, eq, accounts-daemon.service]'`
      returns that one row. Before the change it depended on the punctuation in
      the name, which is the worst kind of rule to have to remember.
- [x] A marked reference to a column that does not exist is refused by name,
      and the message says what the dot did: "unknown systemd column 'service'
      on the right of 'name' — a value written with a leading dot is a column
      reference, not text. Write 'service' without the dot to compare against
      the literal. Valid columns: …". That is `eval::validate_fields`, which
      now walks both sides of a leaf.
- [x] A marked reference that **resolves** now compares the two fields. It used
      to evaluate to `false` whatever the row said — the last silent case in
      the language — and `matches_leaf` has since learned to fetch the other
      field and send it through the same operator code a written value gets.
      So text stays case-insensitive, numbers compare as numbers, instants as
      instants, and a null on either side is false including `!=`. Covered by
      `eval::tests` (three cases) and measured through the CLI: on the system
      tab `[name, eq, .description]` returns the 12 services whose description
      is their own name — the `not-found` ones, where systemd has nothing
      better to call them — and `[name, ne, .description]` returns the other 130. Together they are the 142 rows of the unfiltered level, which is the
      check worth doing: the two halves partition it, so neither is quietly
      matching nothing.
- [x] A `matches` pattern is never taken from a column:
      `[title, matches, .pattern]` is false rather than compiling whatever the
      row holds. A regex out of the data would put one entry per row into the
      pattern cache and let the rows decide what the filter means.
- [x] TUI: the same cases through `Q` on a content level. On the systemd tab,
      `query: [name, eq, .servicename]` is refused and the sentence arrives as
      the pane banner ("Fetch failed: unknown systemd column 'servicename' on
      the right of 'name' — …"). The level does **not** keep its rows: the load
      failed, so the table empties down to its header. A dotted literal
      (`[name, eq, dbus-broker.service]`) then narrows it to that one row, and
      `[name, eq, .description]` returns the three services whose description
      is their own name — the same field-vs-field path the CLI takes, through
      the editor the user actually types in.
- [x] The refused query's banner is cut off at the terminal width, and the half
      that gets lost is the half that helps: the cure ("write it without the
      dot") and the list of valid columns. A failed load now also records a
      notice, so the centre keeps the whole sentence: pressing `z l` after the
      refusal above shows "systemd › Services: Fetch failed: unknown systemd
      column 'servicename' …" wrapped over five lines, ending in the full list
      of valid columns, and `y` copies it. Log only — the pane banner already
      says it once, and a second bar line would only push another message out.
      Every adapter's load errors take that path, not just filter ones.
- [x] No saved query anywhere still spells an old-style reference. Scanned the
      whole query store in `nyd.db`, every view YAML under the config, the
      example views and the local scripts (131 files) for a leaf whose operator
      is a real operator and whose right-hand value is `word.word`: the only
      four hits are the chain-template comments that say a dot there is text.
      A hand-written one would now compare against that text; the fix is a
      leading dot.

## Form scripts — a script that asks, in rounds (`# mode: form`)

A `form` script holds a conversation: it declares fields, gets the answers,
checks them itself and asks again with the values still on screen. The same
rounds run in the popup and in the terminal, which is the point of the chapter —
a form script has to mean the same thing in both. Driven with
`docs/examples/scripts/log_work.py`, which asks for a duration, a day, an
activity, an optional comment and — only for one activity — a reviewer, refuses
more than eight hours at once, and then replaces its fields with a confirmation.

### In the popup

- [x] The script appears in the script menu of its level and starts from there.
      `x` on the tasks tree lists `log_work.py` under
      `✦ Scripts · tasks · task:item`, and `enter` runs it. The first round's
      form comes up as `✦ Log work`: a duration field with its hint
      (`e.g. 1:30, 90m, 1h30`), a date field showing `↳ 2026-09-23` under the
      word `today`, the activity select on `development`, and a four-line
      comment box.
- [x] **`visible_when` is decided in the widget, not in a round.** The
      `reviewed` field hangs on `activity == review` and is simply absent while
      the select says `development` — no process was started to work that out.
- [x] **A rejected value comes back per field, with the input intact.** `20h`
      in the duration field and `ctrl+enter` fetch the same form again with
      `⚠ more than 8 hours at once` in the footer — the script's own rule, not
      the widget's. The round answered without `fields`, so the form on screen
      is the one that stayed.
- [x] What comes back in the field is the **canonical** value: `20h` submits as
      `1200` and is shown as `1200` with `↳ 20 h` under it. A duration is whole
      minutes once it has been submitted, and the round-trip shows it — the
      preview line is what keeps that readable.
- [x] **A new `fields` list replaces the form.** Correcting the duration to
      `1h30` and submitting gets a different dialog, `✦ Log this?`, holding one
      toggle labelled `Log 1h30 of development on today` and defaulted to yes —
      a summary only the script can word, which is why it costs a round rather
      than a condition.
- [x] Confirming ends the conversation: the popup closes, the `result` payload's
      `commands` are dispatched (here `reload`), the pane comes back, and the
      log has nothing to say about it.
- [x] **Declining goes back, and `prefill` is how.** Answering the toggle with
      `no` returns the first form carrying every earlier answer — the fields had
      been replaced, so `input` no longer holds them and the script sends them
      as `prefill` out of its own `state`. The footer carries the general error
      `⚠ nothing was logged`, which is the entry without a field name.
- [x] `esc` on that returned form closes it outright, with no discard prompt:
      every value equals its `prefill`, so nothing the user typed would be lost.

### From the terminal (`script run`)

- [x] The same script, addressed by path, runs the same rounds with prompts:
      `not-yet-done-cli script run docs/examples/scripts/log_work.py`. With
      every field supplied it needs no terminal at all —
      `--set spent=1h30 --set day=today --set activity=development --set
confirm=true </dev/null` prints the `result` payload as JSON
      (`commands: [reload]`, `minutes: 90`) and exits 0. The payload the popup
      would have built from the selected node comes from `--payload FILE`.
- [x] **A `--set` means what a typed answer means.** `spent=1h30` reaches the
      script as `90`, a toggle takes `yes`/`no`/`on`/`off`/`1`/`0`, and a select
      takes only one of its options. Without that a form filled from a cron line
      and the same form filled by hand would hand the script two different
      values.
- [x] A `--set` that cannot mean anything names the flag that wrote it, which is
      the only place left to fix it: `--set spent=banana` →
      "`--set spent=banana` is not a span of time (try `90`, `90m`, `1h30`,
      `1:30`)"; `--set activity=nonsense` → "is not one of development, review,
      meeting"; `--set confirm=maybe` → "is neither a yes nor a no". Exit 1, no
      round run against a value the widget would have refused.
- [x] **Without a terminal nothing waits.** Leaving `spent` out aborts with
      "the form needs a value for `spent` (Time spent) and there is no terminal
      to ask on — supply it with `--set spent=…`" and exit 1, instead of
      blocking on a prompt nobody will see.
- [x] `visible_when` is evaluated against the supplied values too:
      `--set activity=review` reveals `reviewed`, and the run then aborts naming
      _that_ field. A preset decides what the form shows, exactly as a pick in
      the popup does.
- [x] **A conversation that cannot move is stopped, with the complaint.**
      `--set spent=20h` plus every other field leaves nobody to submit anything,
      so the second identical round ends it: "the script asked for the same form
      again and every field is supplied from outside, so a further round would
      change nothing: spent: more than 8 hours at once". The popup needs no such
      brake — there a person submits every round.
- [x] A `--set` no round ever asked for is reported once, at the end, and does
      not fail the run: "--set nonsense=… was never used — no round asked for
      that field". Saying it every round would drown the prompts.
- [x] Two refusals come before the first round rather than halfway through one:
      a script without the header is "… is not a form script — it needs the
      header line `# mode: form`", one without the bit is "… is not executable
      (chmod +x it)". Both exit 1 without spawning anything.
- [x] **A relative script path works.** `script run ./log_work.py` is the
      developing case and the one that used to fail: the child runs in the
      script's own directory, so a relative program path was resolved a second
      time against it and missed. Covered by
      `form_run::tests::a_script_named_by_a_relative_path_still_runs`.

### Every field type at once (`field_tour.py`)

`docs/examples/scripts/field_tour.py` writes nothing and talks to nothing: it
collects one of every field kind, applies the checks a declaration cannot
express, shows what it got and waits for a yes. That makes it the thing to run
against a change to the form driver — everything it asks for is exercised in
four rounds.

- [x] **All eleven kinds come up and behave.** Round one shows `text`, a masked
      `text`, `select`, `multiselect` and `toggle`; round two `date` (the word
      `today` with `↳ 2026-09-23` under it), `datetime`, `number`, `decimal`,
      `duration` (`1h30` with `↳ 1 h 30 min` under it), `multiline` and `file`.
      The multiselect expands its options in place and `space` ticks them.
- [x] **A masked field is bullets on screen and in the summary.** Typing a token
      shows `••••••••••••` in the field, and the confirmation round shows the
      same count of bullets rather than the value.
- [x] **`visible_when` is decided in the widget.** `Approved by` is absent while
      `Urgent` says no and appears the moment it is switched on — no round ran.
- [x] **Every custom check fires on its own field, with the input intact.** A
      four-letter title, `ready` and `blocked` together, an estimate of 4, four
      attachments — each comes back as `⚠ …` in the footer of the field it
      names, and the form is the one that stayed.
- [x] **Two complaints at once land on the topmost field, not the alphabet.** A
      short title plus urgent-without-approver reopens on `Title`; stepping down
      to `Approved by` shows its own message. The messages are ordered by the
      form, not by the map they were kept in — see
      `script_form::tests::messages_follow_the_order_of_the_fields`.
- [x] **The picker fills a multi `file` field.** `enter` opens it titled
      `Attachments (any number)`, ticked files appear in `Selected Files`, and
      `ctrl+o` writes them back as `3 files: …`.
- [x] **Declining the confirmation goes back to the top, prefilled.** Answering
      `No` reopens round one with every value in place — `visible_when`
      re-evaluated from the prefilled toggle, so `Approved by` is there and
      filled — and the general message `⚠ nothing was submitted — change what
you like` under the fields.
- [x] **A round-tripped value comes back normalised, not as typed.** Round two
      reopens with `90` in the duration field, which is what was submitted, and
      the hint under it reads it back as `1 h 30 min`.
- [x] **A result with an empty `commands` closes the form and does nothing.**
      The final yes leaves the tree untouched and the log empty — the script
      asked the front-end for nothing, which is not the same as answering
      nothing.

## Calendar — deleting an event (`d`)

Every backend deletes: CalDAV by the event's UID (the whole series, which a
CalDAV server stores as one resource), Graph and an `external` backend by the
id a read listed (that occurrence alone). Nobody is sent a cancellation. Use test
events you created for the purpose.

- [x] **The command line asks first.** `nyd adapter calendar <event id> delete`
      prints `Delete '<title>'? This removes it from the calendar. (y/n)` and
      deletes nothing; with `--yes` it prints `Deleted “<title>”`.
- [x] **A CalDAV event is gone at the source.** After the delete, a
      `nyd adapter calendar root sync` does not bring it back.
- [x] **An event of an `external` connection is deleted by its backend.**
      The connection's event count at the next sync is one lower.
- [x] **Deleting a connection's last event empties it.** The row disappears
      at once, although a re-fetch of an empty calendar keeps the known events.
- [x] **`d` in the calendar tab.** The confirm popup names the event; `y`
      deletes it and the row disappears without a manual refresh; `n` leaves
      it.
- [x] **An event already gone at the source is still removed.** Delete it
      once through an isolated copy (`XDG_*_HOME` of a `nyd-tui` iso), then
      `nyd adapter calendar <event id> delete --yes` for real prints
      `“<title>” was already gone from the calendar; removed it here`, and
      `ls` no longer lists it.
- [ ] **An `external` event purged elsewhere is still removed.**
      Delete a test event at the source (and empty its trash, if it has one), then
      `nyd adapter calendar <event id> delete --yes` prints `“<title>” was
  already gone from the calendar; removed it here`. (An event that only
      sits in a trash may still have its id: deleting it again then succeeds
      and prints `Deleted`.) The backend half is verified: an id the service
      does not know comes back as not found, not as a failed run.
- [x] **A title with `&` reads back whole.** An event created as `A & B` in a
      CalDAV calendar lists as `A & B`, not `A  B`.

## Calendar — editing an event (`a e`)

CalDAV, Graph and `external` backends edit.
Only the fields the form changed are sent. Use test events you created for the
purpose.

- [ ] **The form opens filled.** `a e` on a timed event shows its title,
      `YYYY-MM-DD HH:MM` start and end in local time, show-as, location and
      notes. On an all-day event start and end are dates, and a one-day event
      ends on the day it starts.
- [ ] **An untouched form sends nothing.** Submitting it unchanged reports
      `Nothing changed`.
- [ ] **A CalDAV edit lands at the source.** Change the location; the status
      reads `Updated “<title>”`, the row shows the new location without a
      manual refresh, and another client (Thunderbird, the web UI) shows it
      too — with the start time zone, alarm and attendees it had before.
- [ ] **Moving an event.** Change start to `tomorrow 15:00` and end to
      `tomorrow 16:00`; the row moves. An end before the start reports `end must be after
start` and nothing is sent.
- [ ] **Timed to all-day and back.** Tick all-day with start and end on the
      same date; the event becomes a one-day all-day event on that date in the
      calendar's own UI (not the day before). Untick it with times; it is timed
      again.
- [ ] **A recurring CalDAV event is refused.** `e e` on an occurrence, change
      the title: the error reads `a recurring event cannot be edited here …`,
      and no occurrence changes.
- [ ] **A CalDAV event changed elsewhere is refused.** Edit it in another
      client, then submit a change from a form opened before the refresh: the
      error asks to reload and edit again. After `r`, the edit goes through.
- [ ] **A Graph edit changes one occurrence.** On a Graph connection, editing
      one occurrence of a series moves only that occurrence.
- [x] **An edit through an external backend lands at the source.** On an
      `external` connection, title, start and end, show-as, location and
      notes each change, and after a `nyd adapter calendar root sync` the
      event reads back with the new values. An emptied location or note reads
      back empty.
- [x] **An `external` backend, timed to all-day and back.** `all_day=true` with
      start and end `tomorrow` reads back as a one-day event on tomorrow's
      date (not the day before); `all_day=false` with times makes it timed
      again.
- [ ] **An `external` backend, an event deleted elsewhere.** Delete a test
      event at the source and empty its trash, then edit it from nyd: the
      error says the event is not on the server any more, not that the run
      failed.
- [x] **From the command line.**
      `nyd adapter calendar <event id> edit --field location=Room2` prints
      `Updated “<title>”` and changes only the location.
- [ ] **A new all-day event lands on its date.** `a a` with all-day ticked and
      start `tomorrow` creates the event on tomorrow's date in the calendar's
      own UI, not the day before.

## Calendar — reading the store, sharing a browser read

Connections are fetched on demand by default: only `r` and a `sync` ask the
server. Between those, the adapter reloads what another process stored every
`store_poll_secs` (30 by default). Two reads of an office365-web connection
at the same time share one run in the account's browser. Listen to the
browser's news with `socat -u UNIX-CONNECT:$XDG_RUNTIME_DIR/nyd-office365-<account>.sock -`.

- [x] **The tab shows the store when it opens.** With `auto_connect: on_open`
      and no connection `fetch: live`, opening the tab lists the stored events
      at once and starts no browser.
- [x] **A sync by another process shows up without a key.** Raise the
      `revision` of a connection in `calendar_sync` (a `sync` does this) and
      change a stored title: the tab shows the new title within 30 s.
- [x] **A read asked while one is running joins it.** `r` in the tab, and two
      seconds later `nyd adapter calendar root sync`: the browser says
      `started` once, then `joined` with `ahead: 0`, and one `over` answers
      both.
- [x] **A read asked right after another takes its result.** A second
      `nyd adapter calendar root sync` within two minutes of the last run's
      start returns in a few seconds with the same counts, and the browser
      says nothing.
- [ ] **The sign-in banner comes down after a later run.** A browser whose
      first run failed (or had no sign-in) and whose session then needs one:
      approve the number, and the `Connecting… <account>: …` line disappears
      once the run is over. It stayed up for good in a test on 2026-10-11 —
      the attention is only withdrawn at the end of a browser's first run.

## Date words — German

Any date field with a preview (a task's due date in the add/edit form), and
the trackings query (`q e`).

- [ ] `morgen 18 Uhr` previews tomorrow 18:00; `übermorgen` the day after
      tomorrow; `Fr` the coming Friday (today, on a Friday).
- [ ] `morgen früh` is tomorrow 09:00, `heute morgen` today 09:00 — `morgen`
      on its own stays tomorrow.
- [ ] `Ende nächster Woche`, `Monatsende`, `nächster Werktag`, `in 3 Tagen`,
      `8.10.`, `08.10.2026 14:30` and `halb 3` (02:30) all resolve.
- [ ] `[started_at, gt, letzten Montag]` in the trackings query matches the
      same rows as `last monday`.
- [ ] English is unchanged: `tomorrow morning`, `next friday 8pm`, `eod`.

## Holding `j` on a long list stops when the key does

Trackings tab (`2`) with a query reaching back far enough for several
thousand rows, e.g. `[started_at, gt, 2020-01-01]` in the `trackings t t`
level.

- [x] Hold `j` for a few seconds, release → the cursor stops at once; no
      rows keep scrolling past after the key is up.
- [x] Same in `tree t r`: the cursor highlight follows every step and stops
      with the key.
- [ ] In `tree t r`, hold `j` from a group row onto a task row → the header
      and columns switch to the task level as the cursor arrives.
- [ ] Hold `j` while a tracking is running → its elapsed cell keeps ticking
      while the cursor moves.
- [ ] Half-page/page scroll and column left/right on the long list respond
      at once; an edit right after a held `j` shows the edited row on save.
