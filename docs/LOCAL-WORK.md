# My work

[简体中文](LOCAL-WORK.zh-CN.md)

Follow a single team through a development task or a shift. Start in a Git project, match column headings or give the team your own task names. The dashboard marks the work as a demo. All progress, counts, exceptions and handoffs are simulated offline. The app never posts inventory changes, ships orders or writes back to a source table.

## Start in a Git project

In a folder containing `.git`, run `imbusy`. The default is a single software team in Kanban. Press `b` to see the same work in Explore. Press `Enter` to inspect a sample change, follow a simulated test from failure to retry, and see which tasks it holds up. Use `↑` / `↓` to change tasks, `Space` to pause and `Esc` to go back.

To select a project from elsewhere, press `L` then `o`, drop the project folder and press `Enter`. In the preview, `←` / `→` cycles through development, bug fixes, features, tests, documentation, releases and refactoring. `r` restores the suggestion. Press `Enter` again to start. To switch to a warehouse shift, use `↑` / `↓` to choose a different job.

```sh
imbusy --list --local .
imbusy --setup --local .
imbusy --profile software --mode explore
imbusy --no-auto-git
```

### What the Git label means

- Only the selected folder is checked. A `.git` directory or regular file selects software before any business keywords. There is no search in parent folders. Worktree and submodule marker files stay closed. The app ignores symbolic links used as Git markers or HEAD files.
- Project markers choose an example. For instance, `Cargo.toml` suggests Rust, `package.json` suggests Web and `pyproject.toml` suggests Python. If the fixed markers miss, the app checks up to 256 top-level entries for project extensions such as `.csproj`. Standard test, docs and CI locations can add badges. Source and manifest contents stay closed.
- The recognizer reads at most 29 bytes of a regular `.git/HEAD`. It stops at the slash after a category such as `fix/` or `feat/`. A detached HEAD, unfamiliar branch or unreadable HEAD falls back to general development. The app never uses a commit ID, author, remote URL or real name in the simulation. It runs no Git commands, hooks, tests or builds.
- **Git · Masked** means the screen may reveal a technology, a category and the presence of tests, docs or CI. Names, patches, commands, outcomes and progress come from the demo. Any labels you supply yourself remain visible. For a presentation that reveals no repository hints, use `--profile software`.

An explicit scene, job, checklist or local source takes priority over startup detection. `--mode explore` only changes the view. `--list` alone still lists the catalog. `--use-cwd` matches the current folder like `--local .` and can also suggest jobs from ordinary folders.

Use `--no-auto-git` once, or set `auto_git = false` in your default `config.toml`. Supplying `--config` skips Git detection unless that file opts in with `auto_git = true`. An explicit `--local`, `--use-cwd` or `o` still matches the folder you select. Leave `use_cwd = false` to keep ordinary folders out of startup matching.

## Start a shift

Run `imbusy --setup` or press capital `L` on the board, in Explore or in the demo picker. From an unpacked command-line release, use `./imbusy` or `.\imbusy.exe` on Windows in the unpacked directory. The sample files below are in `examples`.

1. Select **Stock count** with `↑` or `↓`. Review the tasks, outputs and acceptance criteria.
2. Press `v`, type `120` and press `Enter`. You can also adjust the batch size with `←` and `→`. Choose a number from 1 to 99999. You can also type `80 boxes` or `200 pcs`. The unit is visible and accepts letters up to 10 terminal columns. A number on its own keeps the current unit.
3. Press `0`, type “Afternoon count” and press `Enter`. Press `2` to rename the second task to “Count loose goods”. You can also click a row.
4. Press `w` for Kanban or `u` for Explore. Press `Enter` on the preview to start. Press `b` to follow the same task in the other view, `e` to return to the demos or `q` to quit from the main screen.

When entering text, `Ctrl+U` clears the field and `Esc` cancels the edit. On the preview page, `r` restores the current job's defaults and `Esc` discards the preview. Choose a job before editing. Changing jobs resets the batch size and any names you changed on the template tasks.

| Job | Command-line option | Default batch |
| --- | --- | ---: |
| Stock count | `--profile warehouse` | 120 bins |
| Goods receiving | `--profile receiving` | 80 cases |
| Packing orders | `--profile packing` | 160 parcels |
| Sales orders | `--profile sales` | 60 orders |
| Service requests | `--profile support` | 48 tickets |
| Daily work | `--profile office` | 32 items |

## Press h to paste headings

Already looking at a spreadsheet? Copy the row of column names. In My work press `h`, paste and press `Enter` to preview. Try this row.

```text
Arrival date,Purchase order,Supplier,Received qty
```

The app suggests Goods receiving. The field masks your input and matches only the first line, up to 32 KiB. This action opens no files. The app never reads the clipboard on its own. Copy just the headings. If your terminal supports bracketed paste, you can also paste a tab-separated header directly on the preview.

## Press o to suggest a job

In My work, press lowercase `o` and drag **one** table or folder into the terminal, or paste its path. The input field masks the path. Press `Enter` to preview the suggestion, then `Enter` again to start.

Try the [sample stock sheet](../examples/stock.csv). It contains only column headings. Words like “Counted quantity” and “Bin” suggest a stock count. The screen shows generic terms from a built-in dictionary. Use the arrow keys to override the suggestion. If the match is unclear, the app suggests Daily work.

```sh
imbusy --list --local examples/stock.csv
imbusy --setup --local examples/stock.csv
imbusy --profile receiving --volume 64 --unit pallets
```

| Input | What the app matches |
| --- | --- |
| `.xlsx` | Text from the first row of the first sheet. Numbers and formulas are skipped. For encrypted, linked, older or very large workbooks, export the headings to CSV first. The workbook limit is 64 MiB. |
| `.csv`, `.tsv`, `.txt`, `.md` | The first line, up to 32 KiB. Supports UTF-8, GBK and UTF-16 with a byte order mark. An unclear result falls back to the file name. |
| Ordinary folder | Names from the first 256 top-level entries. Dotfiles, `~$` lock files and symbolic links are skipped. Files inside stay closed. An unclear result falls back to the folder name. |

Matching runs once at startup for a Git root or when you select a source. There is no background monitoring or recursive search. Row counts and values in the original table never drive the charts. Use trusted local files. Command-line paths may appear in shell history or process lists. When sharing a screen, pick a job directly or give `o` a file containing only the headings.

## Press T to display your checklist

**Your title and task names will appear on screen, in `--list` output and in exported images.** Choose wording you can share. Copy the [afternoon dispatch example](../examples/packing.txt). Write 1 to 24 tasks, one per line, with an optional `# Title` at the top. Save as UTF-8 text or Markdown up to 32 KiB, with at most 72 characters per name.

```text
# Afternoon dispatch
Sort orders by pickup time
Pick items for each order
Check quantities and seal boxes
Match labels to parcels
Hand parcels to the driver
```

Select Packing orders, press capital `T`, enter the checklist path and press `Enter` to preview. Use `Tab` to page through longer lists and `1` to `5` to rename a task on the current page. Each task gets one agent. For lists longer than five tasks, the first task prepares the work and the last signs it off. The middle tasks form three groups in list order. Work within a group runs in parallel. The whole group must finish before the next starts. The job supplies the default unit and acceptance criteria. Custom names stay as written when you change languages.

```sh
imbusy --profile packing --tasks examples/packing.txt --mode explore
```

## Read the lines

The six non-software jobs simulate batches. Press `Enter` on the board or in Explore to freeze the simulation. Use `←` and `→` to inspect up to 90 seconds of the current batch. `Home` and `End` jump to the first and latest available samples. Use `↑` and `↓` to select a task. The task panel stays at the time you opened the report while the chart follows the cursor. `Esc` or `Enter` restores the previous playback state.

![Inspect a snapshot of 120 bins with 40 checked and 80 pending](../assets/preview-readings.png)

- The cyan line shows bins logged. Tom has counted 100% of the batch, so all 120 bins are on the count sheet.
- The green line shows bins checked. Eva has reached 34% on the comparison task. Rounding 120 × 34% down gives 40. The checked count can never exceed the logged count.
- Another 80 bins await comparison. No bins are unstarted. **40 + 80 + 0 = 120**. A pending check alone says nothing about whether a bin has a discrepancy.

Each line uses its owner's highest progress this batch. A retry never subtracts or counts the same work twice. Each simulated second retains the latest sample. Counts start over with the next batch.

## Use the same setup tomorrow

On the preview, press `s`, read the prompt and confirm with `Enter`. Next time, open My work, press `p` and review the setup before starting. Saving replaces one **plain-text** file containing the job, view, settings and any titles or checklist items you supplied. A software plan stores the generic technology and type of work. File paths, real branch names, recognition badges, table data and playback progress are omitted.

The file is `my-work.toml` under `$XDG_CONFIG_HOME/imbusy` or, if unset, `$HOME/.config/imbusy`. Delete this file to forget the setup. Your usual `config.toml` stays unchanged. To launch with the saved setup directly, pass its path to `--config`.
