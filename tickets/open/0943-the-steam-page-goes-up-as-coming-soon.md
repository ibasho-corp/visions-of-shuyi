---
id: "0943"
title: "The Steam page goes up as Coming Soon, with its trailer and AI disclosure"
type: infra
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0906", "0907", "0939", "0940", "0941", "0942", "1064", "1268"]
nick_input: setup
completed:
---

# 0943 — The Steam page goes up as Coming Soon

## Context

Wishlists can only start once the Steam page is public, and the
research of 2026-12-20
([`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md))
recommends that the page going live, with a trailer, be the first real
public post: no hype push before there is a wishlist button. The small
teams that met the bar had their page up 6–24 months before launch. The
date is Nick's (0939). **0939's question 2 may remove 1064 from
`blocked_by`** (the page goes up before the Act 1 playtest); this ticket
then names the chapters the page may show.

Steam work was once one ticket, 0903 (the Steamworks SDK in the build, the
Deck). The store page needs none of that, so it moved here: 0903 keeps
the SDK, the depots and the Deck. **This ticket owns the Steamworks
account setup** (it was 0903's) and gives 0903 the real App ID.

The page is written in English first; whether a Chinese page goes up the
same day is 0939's answer.

Steam store pages also list a game's **accessibility features**, and players
can filter by them. The developer fills them in with a wizard on the store
page's *Basic Info* tab
([documentation](https://partner.steamgames.com/doc/accessibility_features)).
They are free visibility, and a promise the build has to keep.

**The content survey** has three sections, and Steamworks wants all of them
before its review: General Content, Mature Content and Generative AI. The
General answers give the regional ratings. Since 2024-11-15 a game with no
valid rating is hidden from customers in Germany. The game has fights,
deaths and burning villages, so the answers need someone who has read the
content. (Steamworks' public pages, read on 2026-12-22; the questions
themselves are behind the partner login.)

**The order of the reveal kit.** 1268 sets the kit's tooling up with a
placeholder store address. The first real kit is made here, and it needs
the store's address and the captures of 0941 and 0942. So Nick creates the
app first, the kit is sealed second, and the page goes public last.

Amended 2026-12-22 (full audit): the accessibility features and the whole
content survey were added, and the steps were put in the order the reveal
kit needs ([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

**Setup** (Nick's account, money and acceptance of Valve's terms; the
agent clicks nothing that agrees, pays or submits):

1. Register at <https://partner.steamgames.com>, sign the agreements,
   fill in the tax and bank forms, and pay the app fee ($100 when this
   was written).
2. Create the app; tell the session the **App ID** and the store page's
   address. The session seals the reveal kit before step 5.
3. Paste the texts and upload the pictures and trailer this ticket
   prepares (the PR lists each field and the file that goes in it), and
   answer the accessibility wizard from its table. Read the drafted answers
   to the content survey, correct what is wrong, and submit it: the answers
   are his statement to Valve.
4. Submit the page for Valve's review, then press **Publish Coming Soon**
   on the date 0939 chose, **only after the session says that the kit is
   sealed and its digest is pushed**.
5. Post the trailer the same day where 0939 said (the report suggests
   r/TacticsGames, r/StrategyRPG and r/IndieGaming, and r/fireemblem only
   where its self-promotion rules allow). Only Nick posts.

## Scope

**In:**
- `docs/release/steam-page.md`: every store-page field with its text
  (short description, about, the features list, the system
  requirements, tags, genres, supported languages as Interface /
  Subtitles per 0940's answer; never Full Audio, since the game has no
  voices, 1770), the capsule and screenshot
  files (0941) and the trailer (0942) per slot.
  Store text follows `docs/design/title.md`'s trademark precautions.
- The page's text carries the **security contact** 0938 records, if 0938 is
  done; if not, add a line to 0938 to put it on this page.
- `docs/release/content-survey.md`: a drafted answer to every question of
  the **three sections**, each with where in Act 1's content it comes from
  (a battle or scene id). The Generative AI section is 0907's
  `docs/release/store-disclosure.md`, pasted. An answer that needs plot
  details keeps them in the private repository (`launch/content-survey.md`)
  and says so. The questions are visible only to Nick: ask him to paste
  them. If a later chapter changes an answer, its ticket updates the file,
  and Nick the survey.
- In `steam-page.md` too, **the accessibility features wizard**: a table
  with one row per feature Steam lists that day, yes or no, and the option,
  screen or ticket that proves it. **Claim only what the build on the page does.**
  Read each definition first; a name can promise more than it seems to. On
  2026-12-22 the list had about 20 features. To start from, each to be checked:
  - *Likely yes:* keyboard only, separate volume controls (music, sound,
    ambience).
  - *Not today:* adjustable text size (1714 decides), color alternatives
    (1729 decides), camera comfort (0093 decides the shaking and flashes),
    narrated menus.
  - *Depends on the definition:* saving at any time (a battle can be
    suspended), adjustable difficulty (Classic and Casual; 0098), subtitle
    options.
  - *Timed presses* (0086, 1093): "playable without quick time events" and
    "at your own pace" are yes only if their Off setting works everywhere, or
    if they aren't in the build.
- The demo's page (0945) and the Playdate Catalog (1053) need answers of
  their own: the demo's build may differ, and Panic asks its own questions.
  Leave a line in both tickets that points to this table.
- **The first real reveal kit**, before anything is public (`cargo shuyi
  reveal prepare`; the `shuyi-ship` skill and `docs/releasing.md`): in
  `shuyi.ron`'s `reveal` part, replace 1268's placeholder `store_url` with
  the real address and list the captures of 0941 and 0942.
- `shuyi.ron` and the release docs get the real App ID; tell 0903.
- If 0901 is done, the itch.io page's text matches this page's and goes
  public the same day; if not, add that line to 0901.
- Nick's to-do list for launch day in the PR body.

**Out (do not do):**
- The Steamworks SDK in the build, depots, the Deck (0903).
- The demo app and Next Fest (0945).
- Posting anywhere, sending mail, accepting any terms, paying.
- Store text written by AI as if by the writer: the page's text is
  plain description, approved by Nick, not script lines (AGENTS.md
  rule 3's pause on script writing stands).

## Implementation steps

1. Read `assets-private/launch/plan.md` (0939), 0940's answers, 0907's
   disclosure and 0941/0942's files.
2. Read Steamworks' store-page documentation for today's fields and
   review rules, its content survey and Germany pages, and its
   accessibility documentation; draft `docs/release/steam-page.md` and
   `docs/release/content-survey.md`. Check each accessibility "yes" in the
   build.
3. Show Nick the texts; revise as he asks.
4. Hand Nick the setup list. He creates the app and gives the App ID; put
   it in the config and in 0903.
5. Check that the store page's address is known while the page is still
   hidden (it is usually `https://store.steampowered.com/app/<App ID>/`;
   confirm it in Steamworks). If it can't be known yet, stop and tell Nick:
   the kit can't be sealed without it.
6. Put that address and the captures in the `reveal` part, run `reveal
   prepare`, check a copy with `reveal verify --digest`, and commit and
   **push** the digest (the kit itself goes in the private repository).
7. Tell Nick that the kit is sealed. Only then does he press **Publish
   Coming Soon**.

## Acceptance criteria

- [ ] `docs/release/steam-page.md` has every field's text and every slot's file, and the security contact if 0938 is done.
- [ ] All three sections of the content survey are complete, each answer in `docs/release/content-survey.md` names its source, and the Generative AI answer matches `store-disclosure.md`.
- [ ] Once the survey is submitted, the app's German rating and its availability there were checked, and what was found is in `content-survey.md` (a complete survey is needed for it, not a guarantee).
- [ ] `steam-page.md` has a row for every accessibility feature Steam lists, and each yes names the option or ticket that proves it; 0945 and 1053 point to the table.
- [ ] The reveal kit is made with the real store address and 0941's and 0942's captures, and its digest is pushed before the page is public (`cargo shuyi reveal verify --digest` passes).
- [ ] The real App ID is in the repository's config and in 0903's text.
- [ ] The Steam page is public as Coming Soon (Nick's word in the PR; its URL in `shuyi.ron`).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (docs and config); the reveal kit's own verify is the check.

## Completion notes
