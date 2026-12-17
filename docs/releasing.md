# Releasing

Releases are cut by pushing a tag ([ADR-0009](adr/0009-distribution.md)):

1. Bump `version` in the root `Cargo.toml`'s `[workspace.package]` and merge
   that change to `main`.
2. `git tag vX.Y.Z && git push origin vX.Y.Z`. `cargo shuyi export --plan
   --tag vX.Y.Z` checks the tag first: it fails (`SH0001`) unless the tag is
   `v` and the version, and the workflow's `check-version` job runs it.
3. The [release workflow](../.github/workflows/release.yml) runs `cargo shuyi
   export <target> --release` for each target the plan says CI builds
   (Windows, Linux, macOS universal and web; the Playdate is check-only), on
   the plan's runner and, for Linux, in its image, with the bought art and the
   game's content, checks each final package
   (`scripts/check-release-package.sh`), and attests `SHA256SUMS`. It makes
   no GitHub Release (ticket 0920, ADR-0127): each package's reports and
   `SHA256SUMS` stay as the run's artifacts, and the packages themselves
   leave nothing behind (below).
4. Beside the packages, its `ship-bar` job runs `cargo shuyi verify
   --complete` (ticket 1527): `play.ron`'s scenarios, then the ship bar,
   its `ship:` part, each part checked through the game's tools (title,
   menus, pause, settings with rebinding, the HUD, win, lose, restart, the
   levels, audio cues, credits, no placeholder text, the web export;
   `SH2201`–`SH2213`, `cargo shuyi explain` says how to fix one). Its
   summary lists every part. No package waits on it, so read it before
   shipping a build: a part that fails is a ticket, not a hand check.
   On 2026-12-16 six of thirteen held; tickets 1529–1533 hold the rest.
   Locally, `cargo shuyi verify --complete` needs
   `dist/licenses/THIRD_PARTY_LICENSES.html` first (the `licenses` job's
   `cargo about generate` line), or the web part fails on it.

## Where each build goes

The game's content and story are private (ADR-0117, ticket 0158), and so is
the bought art's source (ADR-0040). Anything public on GitHub, a Pages site,
a release or a workflow's artifacts, can be downloaded by anyone, so a build
with the content goes straight from its job to a restricted itch.io page.
There is no public build at all: GitHub Pages is off and no GitHub Release is
made (ticket 0920, ADR-0127).

| Build | Where | Who can open it | Workflow |
| ----- | ----- | --------------- | -------- |
| Full web build: content, bought art, debug tools | the playtest page, itch.io `ITCH_PLAYTEST_PROJECT`, channel `web` | Nick, with the page's password | `playtest-itch.yml`, each push to `main` and by hand |
| The Chapter 1 demo (web and Windows) | the demo's two itch.io pages (below) | the writers applying | `demo.yml`, by hand |
| The writer's script preview on the web: bought art, **no scripts** | the preview's itch.io page, `ITCH_PREVIEW_PROJECT`, channel `web` (below) | the writers trying out, with the page's password | `story-kit.yml`, by hand only (its nightly run builds and checks it) |
| A release's packages | nowhere yet: built and checked, then left in their job; the store's itch.io page (ticket 0901) will take them | — | `release.yml`, on a tag |
| A release's debug files (Windows, Linux) | a release `debug-v<version>` of the private assets repository (below) | whoever can read that repository | `release.yml`, on a tag |

Nothing goes to GitHub Pages or a GitHub Release.

A web build plays its sound through the engine's own output, a Web Audio
`AudioWorklet` (ticket 1241, engine ADR-0075), which a browser runs only on
an HTTPS page or `localhost`. Every page above is itch.io's, which serves
its HTML5 games over HTTPS (`html-classic.itch.zone`); a page served over
plain HTTP would run the game silent.

### The playtest page

`ITCH_PLAYTEST_PROJECT` is a repository variable naming `<user>/<project>`
of an itch.io HTML project, **Restricted** with **Also allow a password to
view page** (a password of its own, not the demo's). Each push to `main`
builds the full game for the web (`cargo shuyi web --release --debug-tools
--private-assets`, the content checked out) and runs `butler push dist/web
<user>/<project>:web`; pushes in a row upload only the last. Without the
secret `BUTLER_API_KEY` or the variable, the job builds, says it didn't
publish, and stays green. Once, after the first push: on the project's
**Edit game** page, tick **This file will be played in the browser** for the
`web` upload, **Save**. The password and the `html-classic.itch.zone`
address behave as the web demo's (below).

## What a release holds

`shuyi.ron`'s `export` part names what a package holds beside what the exporter
writes (the program, `NOTICES.txt`, `HOW-TO-OPEN.txt`). A file it names that
isn't there refuses the export; only `voice` is optional, and only for a build
without the bought art (a fork's or a pull request's, which has no clips). A
build with the art ships its voices (ADR-0046, ticket 0929), and three checks
refuse one without them: the `private-assets` action fails a run that asked
for the art and its voices when the private repository's checkout has no
`voice/`; `scripts/check-release-package.sh` with its `private-assets`
argument fails when the repository has no `voice/`; and the demo's *Check the
reports* fails a build with the art whose package folder has no
`voice/en/cast.ron`. On macOS the folders are inside the `.app`, in
`Contents/Resources`.

The desktops' and the web's programs read `assets/` (with the content over it)
from `trpg-app.pack` beside them, which the export bakes with the game's tools
and checks against the files (ADR-0120). A package without it, or with a
damaged one or one of another version, says in place of the title which file
is missing and to keep it next to the program or download the game again,
with the engine's own message on a line below (ticket 0929); the package's
`README.txt` names the pack and the `voice` folder among the files to keep
beside the program on Windows and Linux. `cargo shuyi bake --target desktop --out <file>`
bakes one by hand, and `--check` proves it. The bought art stays in the
program. A new file of `assets/` or of the content needs its line in the
`disclosure` parts' `allowed_pack_entries` (the demo's too if it keeps it); an
xtask test names it.

Its `disclosure` part is the list a package is held to (ticket 1208): a file it
doesn't name, a forbidden path or a canary from the test files refuses the
export with `SH3012`, names the file and its source, and removes the package. A
new track or voice clip needs its two lines there, as on macOS it has another
path. The check finds what is written plainly: it guards against mistakes, not
against a player digging.

The release run keeps as its artifacts, never in a package:

- `<package>.export-report.json` and `<package>.exposure-report.json`: the
  version, the sizes, the signing, and every file of the package with its hash.
  The job checks that only these and the package's SHA-256 leave it and that
  neither report holds a line of dialogue.
- `SHA256SUMS`: one line per package, `<sha256>  <file>`, the file as the
  package job left it (`visions-of-shuyi-<version>-windows.zip`, `-linux.tar.gz`,
  `-web.zip`, and `-macos.zip`, the `.app`'s folder zipped by `ditto`). The
  run's `attest` job attests these digests (`actions/attest`): where and from which
  commit each package was built, though no package is published.

**Check a package** against it, in the folder that holds both:

```bash
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify visions-of-shuyi-0.3.0-windows.zip --repo ibasho-corp/visions-of-shuyi
```

(`shasum -a 256 -c` on macOS.) The first says `OK` for each package there; the
second that GitHub's runner of this repository built it.

The export also writes `<package>.debug` (Windows and Linux), which reads a
player's crash report. It is the whole program before stripping, content
included, so it goes to the private assets repository instead (below).

## The debug files

A real release puts each `.debug` straight from its package job on the
release `debug-v<version>` of the private assets repository,
[`ibasho-corp/visions-of-shuyi-assets`](https://github.com/ibasho-corp/visions-of-shuyi-assets/releases),
named `visions-of-shuyi-<version>-<windows-x64|linux-x64>.debug`
(`scripts/upload-debug-file.sh`; ticket 0917). The first job there makes the
release; a rerun replaces the file. A dry run builds and checks the debug
file and uploads nothing.

**Fetch one for a crash report** (anyone who can read the private
repository, with `gh` signed in):

```bash
gh release download debug-v0.2.0 -R ibasho-corp/visions-of-shuyi-assets -p '*windows-x64.debug' -D dist/debug
```

It holds the program's symbols and line tables at the same places as the
shipped program (`scripts/check-release-package.sh` checks it), so a
code address in the shipped program reads as a function, file and line.

**Read a player's report** (`crash-<when>.ron`, from the game's data
folder; ticket 0918), with the `logs/latest.log` they sent beside it
(`docs/session-records.md`, *The log file*: the panic's line and the
warnings before it), and the debug file of the version its `game` names
(its `target` names the package: `windows x86_64 release`):

```bash
cargo shuyi crash crash-1700000000123.ron --symbols dist/debug/visions-of-shuyi-0.2.0-windows-x64.debug
```

It needs no game (ticket 1393, engine tickets 2520 and 3441): the panic's
message and place, the versions, the frame, the screen on top, the log's
last lines, whether the report holds a battle record (`a record of play:
replay --crash replays it`, below), then the stack's `frames`, innermost
first, each named with its function, file and line, inlined frames
included. `--json` gives the same as JSON (`has_record`, `frames`). The
first frames are the engine's crash hook and the standard library's
panic; the panicking function follows them, at the report's `location`.
`in another module` is a frame in a system library. Without `--symbols`
the frames are offsets into the program.

- `SH3020` (`cargo shuyi explain SH3020`): the file isn't a debug file,
  the package's program or something else given in its place.
- A `limits` line saying that N of M frames fall outside every function:
  the debug file is of another version. Not every wrong file says so: a
  debug file of another build can name frames with functions that never
  ran there, so fetch the one whose version is the report's `game`.

**Why there.** The file is as private as the content it embeds (ADR-0117
§4), so it can't be on this repository's release or an artifact. Compared:

| Place | Cost | Who can read | Secret |
| ----- | ---- | ------------ | ------ |
| A release of the private assets repository (**chosen**) | free (a release asset up to 2 GiB) | the private repository's collaborators; `gh release download` fetches one by version | a new one, `DEBUG_FILES_TOKEN` |
| A restricted itch.io project of its own | free | Nick, from the project's page | none new (`BUTLER_API_KEY`) |

itch.io keeps one build per channel and butler has no documented command
to download one, so each version would need a channel of its own and a
crash report a visit to the page in a browser. The private repository
already holds what the file embeds, keeps one release per version, and an
agent reading a crash report fetches the file with `gh`.

`DEBUG_FILES_TOKEN` is a secret of this repository: a fine-grained token
of the `ibasho-corp` organization's (remade 2026-11-30 after the move, no expiry) with **Contents: Read and write**
on `ibasho-corp/visions-of-shuyi-assets` only. Workflows of this repository can
use it, never a fork's pull request; only `release.yml` does. A real release
without it fails at **Keep the debug file private**, before the GitHub
Release. **Make a new one** (if it's revoked or leaks): github.com →
Settings → Developer settings → Personal access tokens → Fine-grained
tokens → Generate new token, Repository access *Only select repositories*,
`visions-of-shuyi-assets`, Permissions *Contents: Read and write*; then this
repository's Settings → Secrets and variables → Actions → `DEBUG_FILES_TOKEN`
→ Update.

Why Windows builds with the GNU toolchain:
[ADR-0108](adr/0108-windows-release-builds-with-the-gnu-toolchain.md).

## One package by hand

Make `dist/licenses/` first; `cargo install --locked cargo-about` gives the
tool. MSYS2's `mingw64/bin` must be on `PATH`, for `objcopy` and `windres`.
A release `web` package (the game's or the demo's) needs Binaryen's
`wasm-opt` on `PATH` too, and fails with `SH1003` without it (engine
ADR-0094): `pacman -S mingw-w64-x86_64-binaryen` in MSYS2, or a release
from [github.com/WebAssembly/binaryen](https://github.com/WebAssembly/binaryen/releases).
CI installs the version pinned in `.github/actions/binaryen/action.yml`.

```bash
cargo about generate -m crates/app/Cargo.toml about.hbs -o dist/licenses/THIRD_PARTY_LICENSES.html
cargo shuyi export windows --release
bash scripts/check-release-package.sh windows dist/export/windows private-assets
```

Without the bought art (`assets-private/`), export with `--without
private-assets` and leave the check's last argument off. The Linux package
builds in the sniper SDK: the engine's `docs/targets/desktop.md`.

## A dry run

To try the whole pipeline without cutting a real release, run it manually via
**Actions → Release → Run workflow** on any branch: this does a dry run
(builds and checks the four packages and uploads only their reports and
SHA-256 lines as workflow artifacts, `kept-<target>`; the `sums` job shows
`SHA256SUMS` in the run's summary; it creates no release and attests nothing).
**fake_tag** checks a tag of your choosing with the plan: `v0.0.0` must fail at
`check-version`.

## A press or playtest copy

A closed build handed to one person before release (press, a publisher, a
playtester outside the team) is a copy marked for them (ticket 1272, the
engine's ADR-0118, the `shuyi-ship` skill's step 10). Who gets one is
Nick's call.

**What a mark can and can't show.** A mark is a deterrent and
circumstantial evidence, **never proof**. Each copy holds the recipient's
8-character code three times: in the program, in the pack's layout and in
the low bits of one picture of the pack (`shuyi.ron`'s `export:
(overlay_picture: "portraits/lead_m/sad.png")`, the lead's placeholder
portrait, changed by at most 3 per color channel; the bought art is inside
the program, not the pack, so it can't carry this mark). Any one mark left names the copy. But two recipients
who compare their copies can find and remove all three; repacking the pack
loses its mark, saving the picture again at a lower quality loses that one,
and overwriting the program's field loses the third. A match says *whose
copy this was*, not who leaked it. Pair each copy with a store key of the
recipient's own (Steam or itch.io): the key names the account that played,
which no mark in a file can.

**Before the first copy, once:**

- The reveal kit must exist and verify (ticket 1268): the ledger of copies
  is kept beside the kit's folder, `recipients.ron` next to `reveal/`.
- A signing key of its own: `ssh-keygen -t ed25519 -f
  ~/.ssh/shuyi-recipients` (a passphrase needs `ssh-agent`). It signs the
  ledger and draws each recipient's code, so only its holder can make a
  copy that names someone. Keep it in `~/.ssh/` on the machine that makes
  copies, with a backup offline, and never in a repository, this one or the
  private one: CI's build key reads the private repository. Set
  `SHUYI_SIGNING_KEY` to its path, or pass `--signing-key`.

**Make a copy** (a release build, with the bought art as always):

```bash
cargo about generate -m crates/app/Cargo.toml about.hbs -o dist/licenses/THIRD_PARTY_LICENSES.html
cargo shuyi export windows --release --recipient press-jane --label "Jane, Example Magazine"
```

The id is 1 to 64 letters, digits, `.`, `_` and `-`; the label is who it is
for, in words. The package is built as for a release and passes its gates,
then copied into `dist/recipients/<id>/windows/` and marked, and the copy
is held to the `disclosure` part again. `linux`, `macos` and `web` work the
same; the Playdate has no copies. Making the same recipient's copy again
from the same build gives the same copy.

**The ledger**, `recipients.ron` and its signature `recipients.ron.sig`
beside the kit, gets an entry for each copy: the id and label, the day, the
code, the target and version, the base package's and the copy's SHA-256,
and the kit's digest. It lives with the kit in the private repository's
checkout (`assets-private/`), outside `content/`, which the build embeds,
and never in this repository: commit and push both files there after each
copy, so the record is kept and dated. A ledger signed by another key, or
changed by hand, is refused.

**Check a file that turned up** (a zip, a folder, the program, the pack or
a PNG):

```bash
cargo shuyi export --detect-recipient leaked/visions-of-shuyi-windows.zip
```

It lists each mark it read, the code it holds and whom the signed ledger
gave it; on the public build it says "no mark found". Report a match with
the limit above, every time.

## The Chapter 1 demo

The demo (ticket 0914, [ADR-0119](adr/0119-the-chapter-1-demo-is-an-edition-built-from-a-cut-bundle.md))
is the `demo` edition: Chapter 1 and nothing later, ending on "Thanks for
playing" and "Export save?" (`docs/design/demo.md`). What it keeps of
`assets/` is `crates/content/demo/bundle.txt`.

```bash
cargo shuyi export web --release --edition demo
```

The package is in `dist/export/demo/web/`. **Actions → Demo → Run workflow**
builds it with the bought art, checks it, and pushes it to the demo's itch.io
page (below). It uploads nothing to GitHub: the demo embeds the game's content
from the private repository, and a public repository's artifacts are anyone's
(ADR-0117 §4). Every pull request that changes `assets/`, `crates/content/` or `shuyi.ron`
exports it without the art, so a later chapter that reaches a file the demo
keeps fails there.

### The demo's itch.io pages

The demo has two itch.io projects of its own (ticket 0915), kept apart from the
full game's (0901), both **Restricted**, so only the writers applying (0766)
can open them:

- **The web demo** (`ITCH_DEMO_PROJECT`): played in the browser, behind one
  **password**. itch.io's download keys can't open it: a key unlocks
  downloads, and a browser-only page has none.
- **The Windows demo** (`ITCH_DEMO_DESKTOP_PROJECT`): a download, with **no
  password**, opened only by a **download key** per applicant. It is its own
  project because anyone with the web demo's password would otherwise see the
  download, and a key would no longer say whose link leaked.

Both variables are repository variables naming `<user>/<project>`; the
upload key is the secret `BUTLER_API_KEY`.

- **Push them:** **Actions → Demo → Run workflow** on `main` (leave *Push the
  demo to its itch.io project* ticked). One job per target builds the demo,
  checks it against its disclosure list, installs butler
  (`.github/actions/butler`, a pinned version checked by its SHA-256) and runs
  `butler push <package> <user>/<project>:<web|windows>`, with the game's
  version and the commit as the upload's version. A job without the secret or
  its variable builds and checks its demo, says it didn't publish, and stays
  green.
- **Once, after the first push:** on the web project's **Edit game** page,
  tick **This file will be played in the browser** for the `web` upload, set
  the embed size to 1280×720 and tick **Fullscreen button** (Nick's
  setting, 2026-11-12), **Save**. 1280×720 is the game's own 16:9 shape
  (1280 × 720, ticket 0267), so the windowed web game fills it with no
  bars. On the Windows project's, tick **Windows** for the `windows`
  upload, **Save**.
- **Change the web demo's password:** **Edit game → Visibility & access →
  Restricted → Password**, type the new one, **Save**. The old one stops
  working at once; send the new one to the applicants still in the running.
  The game itself is served from an `html-classic.itch.zone` address in the
  page's frame, which plays without the password: someone who got in can pass
  that address on, and a new password doesn't close it. Its path holds the
  upload's build number (`/html/<upload>-<build>/`), so a new push probably
  moves it; that hasn't been checked yet.
- **A key for an applicant:** on the Windows project, **Distribute → Download
  keys → Generate**, one key, the applicant's handle (the packet's mark) as
  its label, the options as they come (*can be claimed* on, *require key to
  be claimed* and *grant external key* off: requiring a claim would make
  every applicant make an itch.io account); copy the key's link into their
  packet. **Turn one off:** the same
  list, the key's **Revoke**. A leaked link names its key, and the key's
  note names the applicant.

### The script preview's itch.io page

The writer's script preview (tickets 0764, 0767) has a web build for the
applicants on trial: the same program, with none of the scripts in it, that
starts on no scenes and plays the `.dlg` files a writer drops on the page.
It is the `story-trial` edition (ticket 0771, ADR-0126), Chapter 1 as the
demo cuts it, so its page of names and faces names only Chapter 1's cast;
the hired writer's Windows kit keeps every name. It holds the bought art, so it
goes to a Restricted itch.io project of its own, never Pages, and never the
private mirror's GitHub Pages (a private repository's Pages site is public).
`ITCH_PREVIEW_PROJECT` is a repository variable naming `<user>/<project>`
of an itch.io HTML project, **Restricted** with **Also allow a password to
view page** (a password of its own, not the demo's).

- **Push it:** **Actions → Story kit → Run workflow**. `story-kit.yml`'s
  `story-preview (web)` job exports `--edition story-trial` for the web,
  checks the Wasm and its pack hold none of three script lines, and runs
  `butler push <package> <user>/<project>:web`. Only a run by hand pushes
  (ticket 0778): the nightly run, when the kit changed, builds and checks
  the preview and skips the push, so during a trial the page stays still
  between Nick's runs. Run it the same day as the Demo run, before sending
  packets, so both pages come from about the same `main`. Without
  `BUTLER_API_KEY` or the variable it builds and checks, says it didn't
  publish, and stays green.
- **Once, after the first push:** on the project's **Edit game** page, tick
  **This file will be played in the browser** for the `web` upload, set the
  embed size to 1280×720 (the game's 16:9 shape, so no bars) and tick
  **Fullscreen button**, **Save**. Put the
  page's link and password in the trial packet (0766) next to the Windows
  zip.
- The password and the `html-classic.itch.zone` address behave as the web
  demo's (above).
