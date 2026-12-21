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
date is Nick's (0939).

Until now Steam work was one ticket, 0903, which waits for the whole
game to be ready (controller rebinding, polish, the Steamworks SDK in the
build). The store page needs none of that, so it moved here: 0903 keeps
the SDK, the depots and the Deck. **This ticket owns the Steamworks
account setup** (it was 0903's) and gives 0903 the real App ID.

The page is written in English first; whether a Chinese page goes up the
same day is 0939's answer.

## Nick input

**Setup** (Nick's account, money and acceptance of Valve's terms; the
agent clicks nothing that agrees, pays or submits):

1. Register at <https://partner.steamgames.com>, sign the agreements,
   fill in the tax and bank forms, and pay the app fee ($100 when this
   was written).
2. Create the app; tell the session the **App ID**.
3. Paste the texts and upload the pictures and trailer this ticket
   prepares (the PR lists each field and the file that goes in it).
4. Submit the page for Valve's review, then press **Publish Coming Soon**
   on the date 0939 chose.
5. Post the trailer the same day where 0939 said (the report suggests
   r/TacticsGames, r/StrategyRPG and r/IndieGaming, and r/fireemblem only
   where its self-promotion rules allow). Only Nick posts.

## Scope

**In:**
- `docs/release/steam-page.md`: every store-page field with its text
  (short description, about, the features list, the system
  requirements, tags, genres, supported languages as Interface /
  Subtitles / Full Audio per 0940's answer), the AI content survey's
  answer pasted from 0907's `docs/release/store-disclosure.md`, the
  capsule and screenshot files (0941) and the trailer (0942) per slot.
  Store text follows `docs/design/title.md`'s trademark precautions.
- The reveal kit before anything is public (`cargo shuyi reveal
  prepare` on the pictures and trailer, with the store URL in the
  `reveal` part of `shuyi.ron` that 1268 adds; the `shuyi-ship` skill).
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

1. Read 0939's `docs/design/launch.md`, 0940's answers, 0907's
   disclosure and 0941/0942's files.
2. Read Steamworks' store-page documentation for today's fields and
   review rules; draft `docs/release/steam-page.md`.
3. Show Nick the texts; revise as he asks.
4. Run the reveal kit; commit its digest the same day (the engine's
   *Before the reveal*).
5. Hand Nick the setup list; once he gives the App ID, put it in the
   config and in 0903.

## Acceptance criteria

- [ ] `docs/release/steam-page.md` has every field's text and every slot's file, and the AI survey answer matches `store-disclosure.md`.
- [ ] The reveal kit is sealed and its digest committed before the page is public (`cargo shuyi reveal verify --digest` passes).
- [ ] The real App ID is in the repository's config and in 0903's text.
- [ ] The Steam page is public as Coming Soon (Nick's word in the PR; its URL in `shuyi.ron`).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (docs and config); the reveal kit's own verify is the check.

## Completion notes
