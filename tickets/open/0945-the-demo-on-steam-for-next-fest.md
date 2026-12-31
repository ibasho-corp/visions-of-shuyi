---
id: "0945"
title: "The demo on Steam, in time for Next Fest (and a Steam Playtest if chosen)"
type: infra
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0092", "0927", "0930", "0939", "0943"]
nick_input: decision
completed:
---

# 0945 — The demo on Steam, in time for Next Fest

## Context

A demo was part of 9 of the 17 successful launches in the research of
2026-12-20
([`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md)),
released 2 weeks to about 10 months before launch, and Next Fest is
confirmed for 4 of them (Survival Log, FrostBound, Cheap Car Repair,
WindStop). The report recommends the public demo about 2 months before
the chosen Next Fest, patched in public every week (Slotbound, Survival
Log's "Improvement Plan" posts). A game takes part in Next Fest once,
before release, and needs a public demo for it.

The game already has a Chapter 1 demo (0914, `docs/design/demo.md`; on a
password-protected itch.io page, 0915). Which slice the Steam demo is,
which Next Fest, and whether a Steam Playtest runs first are 0939's
answers. The Steam page (0943) gives the App ID; a Steam demo is a
separate app attached to it.

**Uploads.** A Steam build goes up with `steamcmd` and an
`app_build.vdf`. 0903 documents that flow and engine#3321 puts it in
`release.yml`. Either order: if 0903's `docs/steam.md` exists, reuse it;
if not, write the demo's upload steps in `docs/steam.md` here and add a
line to 0903 to build on them. The demo doesn't need the Steamworks SDK
in the build (0903's `steam` feature); if 0903 is done, the demo may use
it.

**The demo's last screen.** Today the demo ends with the thank-you card,
"Export save?", then the title (`docs/design/demo.md`, rules 3 to 6).
Those rules were written for the itch.io demo shown to writer applicants;
nothing in them leads a player to the store page. In Next Fest, wishlists
are what the demo is for. Valve's demo documentation
(<https://partner.steamgames.com/doc/store/application/demos>) says a demo
may link to the full game's store page through the Steam overlay
(`ISteamFriends::ActivateGameOverlayToStore`), which needs the Steamworks
SDK, so 0903's `steam` feature. Without the SDK the game would open a
`steam://store/<app id>` or web address itself, and at the current pin
the engine can't: it opens only the game's own folders
(`Platform::open_folder`).

**Known faults to fix before thousands of people play it:**
- 0092: a closed window loses the whole demo run today (the demo has no Load
  Game). Its Windows build ticket joins `blocked_by` here.
- 0927: a Classic player is sent to a Preparations screen the demo doesn't
  have.
- 0930: the Windows demo doesn't say where the exported save went, or that
  the write failed, and that file is the only copy.
- 1431: the pointing hand is cut in half in the Guides, as Nick saw on a
  Steam Deck. Work it first, or show in a picture that it doesn't happen in
  the demo.

**Two gaps in the build.** `demo.yml` exports the web and Windows only, so
nothing says what a Steam Deck runs. And the desktop demo carries all 48
music tracks (83 MB): the demo edition in `shuyi.ron` has no `beside` list of
its own, so it takes the full game's. Chapter 1, the title, the defeat and
the victory pool need about 16 MB; the other 68 MB are downloaded and never
heard (ADR-0119 notes it).

Amended 2026-12-22 (full audit): the end screen's question, the faults above,
the Steam Deck, the music, a reusable upload and private launch files
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

**Decision** (`ask-nick`, once 0943 gives the store address, with
`cargo shuyi frame-png` mockups of each option in the picture look): **does
the demo's ending point to the store page?** Only builds that have a store
address change; the itch.io demo and the writer trial's stay as decided.

- **A. A line on the thank-you card** naming the full game, before the
  export question. No new screen, but it is easy to press past, and nothing
  is there to choose.
- **B. A choice after "Export save?"**: "Wishlist on Steam", which opens the
  page, and "Back to the title". Downside: one more screen after the end.
- **C. B, plus the same choice in the title menu once the demo is finished**
  (recommended): a player who comes back still finds it. Downside: one more
  row in the title menu. If he picks it, ask whether the row shows from the
  start instead, which also reaches a player who stops before the end.
- **D. Nothing in the game**: Steam already links the demo to the full
  game's page in the store and the library.
- **Or describe your own.**

A is about 20 lines of code, B or C about 80 to 120. Opening the page from
the game needs either 0903's `steam` feature or an engine change (Nick's OK
first): ask for that OK in the same talk if he picks B or C.

**Setup** (his account and acceptance; the agent clicks nothing that
agrees or submits):

1. In Steamworks, create the demo app under the game's app (and the
   Playtest app if 0939 said yes); tell the session their App IDs.
2. Register for the Next Fest 0939 chose before its deadline (the
   session gives the date and the link).
3. Add a build account for CI if 0903 hasn't (`steamcmd`'s guard flow).
4. Review and press the buttons that release the demo, once the end
   screen's build ticket is in it.

## Scope

**In:**
- The demo build's depot and its upload (by hand first, then from
  `demo.yml`, beside its itch.io push). The CI job that uploads **takes the
  app, the depots and the package as inputs**, so 0903 and 0947 can send the
  full game with it. It is the game's side of engine#3321: if that is done
  and pinned, call its uploader and write none here.
- **What the Steam Deck runs:** choose the Windows build through Proton or a
  Linux export added to `demo.yml`, write the choice and why in
  `docs/steam.md`, and play the demo through once on that build.
- **How a demo save reaches the full game** (Export at the demo's end, then
  Import in the full game), said on the demo's page and in `docs/steam.md`.
- **The desktop demo's music:** only the tracks its bundle can play (steps
  8 and 9). The web demo is unchanged: a track there loads on first play.
- The demo's store page fields in `docs/release/steam-page.md` (0943's
  file): short text, its own capsule from 0941's set. Check in Steamworks
  whether the demo gets a store page of its own. If it does, add its
  trailer, five screenshots taken in the demo and its own content survey;
  if not, say that it uses the button on the main page.
- The calendar: demo out about 2 months before the Next Fest, a weekly
  patch-notes post as a Steam event (Nick posts it), in the private
  repository's `assets-private/launch/next-fest.md` (`content-change`: a
  private pull request and its pin file), with the Next Fest's dates and
  deadlines read from Steamworks. Dates stay out of this public repository
  until Nick announces them.
- The Playtest app's build, if 0939 chose one.
- The answer on the end screen in `docs/design/demo.md` (a section *On
  Steam*, Nick's words verbatim), and in GDD part 6, *The Chapter 1 demo*,
  if the flow changes (`content-change`).
- Unless he picks D, **a build ticket** for it (`write-ticket`). It says:
  shown only in a build with a store address; a view and a skin (ADR-0054);
  its words by key in `assets/lang/en/ui.ron` and the `test` language pack;
  the address shown as text whenever the page can't be opened; and, for B or
  C, what opens the page (step 7).

**Out (do not do):**
- Changing the demo's slice, the part of the game it holds
  (`docs/design/demo.md` is decided; a new slice is a ticket after 0939).
- Building the end screen (its build ticket), and the itch.io demo's end.
- The web demo's music: leaving tracks out there needs an engine change.
- Press and creator outreach (0946).
- The full game's depots and the Deck (0903).

## Implementation steps

1. Read `assets-private/launch/plan.md` (0939's answers),
   `docs/design/demo.md`, and Steamworks'
   documentation on demos, Playtest and Next Fest.
2. Write the upload steps and the depot layout; upload the demo once by
   hand with Nick's build account.
3. Add the Steam push to the demo workflow as a job with inputs (above),
   skipped and green without its secret (as the butler steps are).
4. Write `assets-private/launch/next-fest.md`: dates, deadlines, the patch cadence
   and Nick's to-do list.
5. Check Valve's current rules on a wishlist prompt inside a demo (the page
   above, the Next Fest page and the store's review rules); note the source
   and date in `docs/steam.md`. If a rule forbids an option,
   drop it before asking.
6. Render the options, ask Nick, record the answer.
7. File the end screen's build ticket. Point it to
   `crates/ui/src/flow/demo.rs` (the demo's flow) and
   `crates/ui/src/screens/title.rs` (the title menu). The page opens through
   the `steam` feature if 0903 is done. If not, it needs an engine change
   (Nick's OK first, the `engine-change` skill): a platform request that
   opens an https address in the player's browser, on desktop and web. Until
   then the ticket shows the address.
8. **The list of tracks.** Compute it, never keep it by hand: from the demo's
   bundle (`trpg_content::bundle::demo_layers`), take the scripts' music, the
   battles' cues, the pools the demo can reach, and the title and defeat
   cues. A command of the game's tool
   program (`crates/tools`; `xtask` can't read the game) copies those files
   from `music/` to `dist/demo-music/`.
   First check what the game does when a track of the manifest has no file:
   the engine's player warns and stays silent when it comes to load one
   (`TrackState::Failed`), but make sure nothing complains at the start.
9. **The package.** Give the `demo` edition in `shuyi.ron` its own `beside`,
   the full game's list with the music replaced by `(path:
   "dist/demo-music", name: "music", optional: true)`.
   - Only the desktop job runs the copy step. On the web the folder isn't
     there, so the optional item drops out and the web build's own `music/`
     stays. (Made there too, it would collide with that folder and refuse
     the export.)
   - Because the item is optional, a forgotten copy step would ship a silent
     demo: the desktop job fails when its package has no `music/`.
   - The demo has no voices: they are cut (1770), and 1771 takes `voice/`
     out of the packages.
   - `allowed_files` is one list for every target of an edition, and the web
     demo still ships all the tracks, so it keeps them. The desktop job
     therefore compares the package's `music/` with the computed list.
   - `the_demo_edition_holds_the_full_games_files_and_its_canaries_only_the_later_chapters`
     (`crates/tools/src/game_tools/tests.rs`) also checks that the edition's
     `beside` is the full game's but for the music.

## Acceptance criteria

- [ ] The demo uploads to its Steam app from CI (a run's log shows the build ID), and is skipped, green, without the secret.
- [ ] `assets-private/launch/next-fest.md` has the chosen Next Fest's dates and deadlines with their source, and the weekly cadence.
- [ ] The demo's page fields are in `docs/release/steam-page.md`.
- [ ] `docs/design/demo.md` has the Steam end screen's answer in Nick's words, and its build ticket is filed (or he picked nothing).
- [ ] The uploaded demo was installed from Steam and played from New Game to the end card, on Windows and on the build the Deck runs.
- [ ] `docs/steam.md` says what the Deck runs and how a demo save reaches the full game; the demo's page says the second too.
- [ ] The desktop demo's `music/` holds exactly the computed tracks (the PR gives the package's size before and after), and the web demo's package is unchanged.
- [ ] The upload job names no app or depot of its own: they are inputs.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Every track the demo asks for is in the computed list: a test over the demo's bundle, beside the one that plays it from New Game to its end (`crates/ui/tests/it/demo.rs`).
- The edition test of step 9.
- For the end screen, its build ticket lists: a harness test that the Steam demo's end offers the store page and then reaches the title, one that a build with no store address and the full game never show it, and one that the address shows when opening fails.
- CI: the demo workflow's dry run passes with the Steam step skipped (0175).

## Completion notes
