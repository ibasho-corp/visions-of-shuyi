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

The report proposes the Steam page going up in February–March 2027,
after the trademark check (0906) and the Act 1 playtest (1064), and a
demo in the June or October 2027 Next Fest. None of that is decided:
when and how the game goes on sale is Nick's call (his money, his name in
public). The tickets after this one (0941–0947) wait for his answers.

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
2. **When does the Steam page go up?** As soon as the trademark check
   and the Act 1 playtest are done (about February–March 2027), or later.
   Wishlists can only start once it's up.
3. **Which Next Fest** gets the demo: June 2027 or October 2027 (or
   later), and is the demo the Chapter 1 demo that exists (0914, 0915)
   or a different slice?
4. **A Steam Playtest** (a separate free app, as Survival Log and
   FrostBound ran) in the spring: yes or no.
5. **Price and launch discount**, within the $4.99–9.99 target. Every
   game that met the bar cost $20 or less; 11 of 17 cost $10 or less.
6. **China:** a Chinese store page and posts on Chinese sites (Bilibili,
   Weibo) at the page's launch, later, or not.
7. **Who posts** the clips and the trailer, and where (X, Bluesky,
   TikTok, YouTube Shorts, Reddit's tactics communities). The agent
   prepares; it never posts.

Record the answers as a new design doc, `docs/design/launch.md`, with
Nick's words verbatim, the rules they set, and *the agent's starting
rules* for anything he leaves open.

## Scope

**In:**
- The questions above, through `ask-nick`.
- `docs/design/launch.md`, and a line in `docs/design/README.md`.
- Updating 0941–0947's text with the dates and choices he makes (for
  example, the Next Fest month in 0945).
- The GDD: if the first release is a cut of the game (question 1),
  update the part that describes the game's structure
  (`assets-private/gdd/`, AGENTS.md rule 11), as a private pull request
  with its pin file (`content-change`).

**Out (do not do):**
- Choosing for Nick, or presenting the report's dates as decided.
- The AI voices and machine translation at launch (0940).
- The hook (0086 and the other hook decisions).
- Creating any account, page or post.

## Implementation steps

1. Read the research report and `docs/design/demo.md`.
2. Check the 2027 Next Fest dates and sign-up deadlines on Steamworks'
   public documentation (partner.steamgames.com/doc/marketing/upcoming_events);
   say which are confirmed.
3. Ask the questions, one per message, with the report's examples.
4. Write `docs/design/launch.md` and update 0941–0947.

## Acceptance criteria

- [ ] `docs/design/launch.md` records each answer in Nick's words, with the rules they set.
- [ ] 0941–0947 name the dates and choices he made, where they depend on them.
- [ ] The GDD is updated if the first release is a cut of the game, or the PR says why not.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes
