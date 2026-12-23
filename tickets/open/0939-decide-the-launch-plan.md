---
id: "0939"
title: "Decide: the launch plan (Early Access or 1.0, the Steam page's date, which Next Fest)"
type: design-decision
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0939 — Decide: the launch plan

## Context

The research of 2026-12-20
([`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md))
studied 17 small-team Steam games that disclose AI use and still reached
70%+ positive reviews, 500+ peak players and about 10K+ sales, plus
Galaxy Unwritten (Nick's example, 2026-12-18), which hasn't reached the
sales bar yet. Its findings for us:

- The genre neighbors and the small teams with no publisher put their
  Steam page up 6–24 months before launch, then ran a Steam Playtest, a
  demo and Next Fest (WindStop, FrostBound, Survival Log, Cheap Car
  Repair, Slotbound). The games that launched off a page up for 3 months
  or less all had a clip that sold itself, a fanbase or a famous series
  behind them; a story tactics RPG with no audience has none of those.
- A Steam game takes part in Next Fest once, before release, with a
  public demo.
- Galaxy Unwritten promised Early Access, shipped as 1.0 and drew
  resentment: the launch format has to be what the page promised.
- China was a big market for about 5 of the 17 games.

**What the page waits for today.** The Steam page (0943), its pictures
(0941), the trailer (0942) and the clips (0944) are all blocked by 1064,
the Act 1 playtest. On 2026-12-22, 1064 had about 135 open tickets
under it, and one of them is 0766, hiring the writer: a person outside the
project stands between today and the first wishlist. Without 1064 and what is
under it, the page needs only about a dozen open tickets. (Counted over
`tickets/open/`: from 1064, follow every `blocked_by` id, and every ticket
whose `blocks` names the one you are at, until nothing new turns up.
1064's own `blocked_by` is empty, so counting that alone shows nothing.)

The report proposes the Steam page going up in February–March 2027,
after the trademark check (0906) and the Act 1 playtest (1064), and a
demo in the June or October 2027 Next Fest. None of that is decided:
when and how the game goes on sale is Nick's call (his money, his name in
public). The tickets after this one (0941–0947) wait for his answers.

**Outside players before the demo.** The only human playtest planned is
1064, Nick alone. The bots measure difficulty, not whether a player cares
about the story, and story and characters are a common complaint in the
genre: machine summaries of Steam reviews (vaporlens.app; its counts, not
ours) give it 95 mentions for Symphony of War, 73 for Triangle Strategy
and 32 for Dark Deity 2. Watching one new player struggle already led to
0098. The Chapter 1 demo is ready to show: it sits on a password-protected
itch.io page (0915).

**The answers are private.** This repository is public, and price,
discount, dates and the plan for China aren't announced. They go in the
private repository's `launch/plan.md`, never in a file, a ticket or a pull
request's text here.

Amended 2026-12-22 (full audit): question 2 says what the page waits for
and offers an earlier date, question 4 asks who outside plays first, and
the answers moved to the private repository
([report](../../docs/research/2026-12-22-full-audit.md)).

The whole game is planned as more than Act 1 (`docs/ROADMAP.md`); what
the first paid release holds is part of this decision.

## Nick input

**Decision** (`ask-nick`, options drawn from real games, plus "describe
your own"), one question at a time:

1. **What goes on sale first, and as what?** For example: Act 1 as Early
   Access with the later acts as updates (Defilade, Scam With Your
   Friends, Zombies Aren't Real did Early Access); the whole game as 1.0
   (Survival Log, Slotbound, Cheap Car Repair); or Act 1 as a complete
   shorter game with the later acts as paid follow-ups.
2. **When does the Steam page go up?** Wishlists can only start once it's
   up. The trademark check (0906) comes first in every case. Tell him the
   count above, recounted that day, and that the writer's hire is in it.
   - **A. After the Act 1 playtest**, as the tickets say now. The pictures
     show the game as it will look. Downside: the page waits for all of
     those tickets and for the writer.
   - **B. As soon as the pictures and the trailer can be made from chapters
     whose look is finished.** The playtest still comes before the demo and
     the release. Downside: screenshots and trailer may age and need
     replacing, and a new page is judged on less of the game. Today only
     Chapter 1 can be filmed freely (0942, *Shot list*).
   - **C. By a date he names**, with what is ready then. Downside: the date
     may come before the pictures are good.
   - Or describe your own.
   - *Recommendation:* B. Wishlists are what a game with no audience needs
     longest, and pictures can be replaced later.
3. **Which Next Fest** gets the demo: June 2027 or October 2027 (or
   later), and is the demo the Chapter 1 demo that exists (0914, 0915)
   or a different slice? Can it also be played in the browser on a public
   itch.io page (easy to try, but it takes players away from the wishlist
   button), or on Steam alone? 0901 needs that answer.
4. **Who outside plays before the public demo?** Three parts:
   - **Who.** (a) 8 to 12 strangers who like Fire Emblem-style games, on
     the password-protected Chapter 1 demo (recommended first): few enough
     to read every answer, but Nick has to find and invite them. (b) A
     Steam Playtest open to anyone (a separate free app, as Survival Log
     and FrostBound ran): many players, but it needs the Steam page up and
     their first impression is public. (c) Friends and family only: easy,
     but they are kind and may not play the genre. (d) Nobody: the
     demo's players are the test, and its reviews are the answer. He can
     pick (a) and then (b).
   - **When.** Recommended: once the hired writer's Chapter 1 is in (0766),
     then again with all of Act 1. Testing the present script would measure
     words that are being replaced.
   - **What result means fixing something before going on?** For example:
     fewer than half would play Chapter 2, or most can't name two party
     members.
5. **Price and launch discount**, within the $4.99–9.99 target. Every
   game that met the bar cost $20 or less; 11 of 17 cost $10 or less.
   Tell him that the browser gets the demo only: itch.io can't charge for
   a game played in the browser, so the paid game is a download there.
6. **China:** a Chinese store page and posts on Chinese sites (Bilibili,
   Weibo) at the page's launch, later, or not.
7. **Who posts** the clips and the trailer, and where (X, Bluesky,
   TikTok, YouTube Shorts, Reddit's tactics communities). The agent
   prepares; it never posts.

Record the answers in `assets-private/launch/plan.md`, with Nick's words
verbatim, the rules they set, and *the agent's starting rules* for
anything he leaves open.

## Scope

**In:**
- The questions above, through `ask-nick`.
- `assets-private/launch/plan.md`, through the `content-change` skill (a
  private pull request and its pin file). Don't add `launch` to
  `private_assets.folders` in `shuyi.ron`: no build needs it.
- One line in `docs/design/README.md` that says where the plan lives and
  quotes no price or date.
- 0901 and 0941–0947 point to the plan where they depend on an answer; they don't
  repeat a price or a date, since tickets are public too.
- **If he picks B:** remove 1064 from `blocked_by` of 0941, 0942, 0943 and
  0944, name in each the chapters it may show, and add 0878 and 0881 to
  `blocked_by` of 0941 and 0942, which reach them only through 1064 today.
  1064 stays before the demo: add it to 0945's `blocked_by`. If he picks C,
  do the same as far as his date needs. Until he answers, 1064 stays.
- 1757 (which moment leads the page) is best asked with this ticket; its
  answers go in the same private plan. Whichever ticket is worked first
  creates the file.
- If he picks testers, (a) or (c): a follow-up ticket (`write-ticket`),
  blocked on 0766 if he waits for the writer. It prepares a one-page
  invitation; a short form (where they stopped, who they liked, who they
  remember by name, the story in one sentence, what confused them, whether
  they skipped scenes, whether they would play on); and a results page
  that groups the answers by scene and battle. Nick sends the invitations
  himself. The testers' names and contacts stay out of this public
  repository, and the demo sends nothing by itself.
- If he picks a Steam Playtest: 0945 says so (it holds the Playtest app).
- The GDD: if the first release is a cut of the game (question 1),
  update the part that describes the game's structure
  (`assets-private/gdd/`, AGENTS.md rule 11), as a private pull request
  with its pin file (`content-change`).

**Out (do not do):**
- Choosing for Nick, or presenting the report's dates as decided.
- The AI voices and machine translation at launch (0940).
- The hook (0086 and the other hook decisions).
- Creating any account, page or post, or contacting a tester.

## Implementation steps

1. Read the research report and `docs/design/demo.md`.
2. Check the 2027 Next Fest dates and sign-up deadlines on Steamworks'
   public documentation (partner.steamgames.com/doc/marketing/upcoming_events);
   say which are confirmed.
3. Recount what 1064 waits for (*Context*). Ask the questions, one per
   message, with the report's examples.
4. Write `assets-private/launch/plan.md`, open its private pull request,
   and update 0901 and 0941–0947.

## Acceptance criteria

- [ ] `assets-private/launch/plan.md` records each answer in Nick's words, with the rules they set, delivered with its pin file.
- [ ] `docs/design/README.md` says where the plan lives. No public file, ticket or PR text holds a price or a date from it.
- [ ] 0901 and 0941–0947 point to the plan, and `blocked_by` of 0941–0945 matches his answer to question 2.
- [ ] The plan says who outside plays before the demo, when, and what result stops the plan; the follow-up ticket exists if he picked testers.
- [ ] The GDD is updated if the first release is a cut of the game, or the PR says why not.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes
