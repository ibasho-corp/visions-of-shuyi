---
id: "0938"
title: "The EU's Cyber Resilience Act: the game's minimal steps, with no lawyer"
type: research
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0938 — The EU's Cyber Resilience Act: the game's minimal steps, with no lawyer

## Context

The EU's Cyber Resilience Act (CRA, Regulation (EU) 2024/2847) puts
security duties on whoever sells a "product with digital elements" in
the EU. Its duty to report actively exploited vulnerabilities has
applied since **2026-09-11**; its full requirements apply from
**2027-12-11**. Visions of Shuyi is a paid game sold in the EU (Steam,
itch.io; ADR-0009). A Steam game with updates, cloud saves and
achievements very likely counts as such a product even though it plays
offline. That is likely, not certain, and nothing here is legal advice.

Nick decided this on 2026-12-19, in Shuyi Engine's ticket 3529 (the
engine's `docs/decisions.md`, *2026-12-19: the legal stance: the EU's
Cyber Resilience Act, agent-written code, the starter code's license,
the community files, the name and outside code*). The engine itself is
free open-source software outside the CRA, but the game answers for the
engine inside it. Nick's words, in part: "im not getting a lawyer for
this", and "if it's minimal we can add this stuff otherwise ... skip
EU". So:

- **Deadline: 2027-12-11**, when the full requirements apply.
- **No lawyer and no paid service**, ever, for this ticket.
- Only the **minimal steps** below. If they turn out not to be minimal,
  stop and ask Nick (see *Nick input*), with "don't sell in the EU" as
  one of the options.

The parts list (SBOM) comes from the engine: engine ticket 2846 makes
`shuyi export` write a CycloneDX SBOM beside each package
(`<folder>.cdx.json`), and its page says what the engine gives a game
for the CRA. Only that one piece needs the engine, so it gets a small
ticket of its own (step 6) and this one doesn't wait: the contact, the
support period, the declaration and the reporting lines need only Nick's
two answers, and the store pages want the contact.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): no longer
waits for engine#2846; keeping the parts list moved to its own ticket.

Related, not this ticket's job: 0906 (the title's trademark check). This
ticket asks 0906's question of no one and asks no lawyer anything.
0943 (the Steam page, moved out of 0903 on 2026-12-21) and 0901
(itch.io) put up the store pages; either
order works with them (step 3).

## Nick input

**Decision** (asked before building, with the `ask-nick` skill; one
question each, nothing technical):

1. **The support period**: how long the game gets security fixes after
   it goes on sale. The CRA's rule is at least five years unless the game
   is expected to be used for less; default **five years from launch**.
2. **The security contact**: default **GitHub's private vulnerability
   reporting** on `ibasho-corp/visions-of-shuyi` (the repository is
   public, so it works there), or an address Nick gives that he is fine
   seeing printed on the store page.

**Stop and ask** (with `ask-nick`) if the work finds the steps are not
minimal: the game would be an "important" or "critical" product (CRA
Annexes III and IV), it would need a notified body or any outside
assessment, or any step needs a lawyer, a paid service or a security
team. Offer at least: do the larger steps; **don't sell in the EU**
(itch.io and Steam can leave out EU countries); or sell anyway and
accept the risk. Write his answer in `docs/release/eu-cra.md` and stop
there if he picks one that changes this ticket.

## Scope

**In:**
1. **A security contact** the player can find: on the store pages'
   text (or in the game's credits or about screen if a store page
   has no room), as Nick chose.
2. **Security fixes during the support period**: a short paragraph in
   `docs/release/eu-cra.md` saying known security holes in the game are
   fixed in updates until the support period ends (its end date written
   out), and that the weekly advisory checks (`security.yml`) are how we
   hear of holes in dependencies.
3. **A self-assessed EU declaration of conformity** and **brief technical
   notes**, in `docs/release/eu-cra.md` (or a second file under
   `docs/release/` it links): the default category, self-assessment
   (module A, no notified body); the product, the version, the
   seller; the risks of an offline single-player game in a few lines
   (what it reads: save files, mods if any, and what it reaches over
   the network, if anything); the parts list, which is `NOTICES.txt` in
   each package until the SBOM ticket of step 6 lands; the contact; the support period.
   Keep it short: a page or two, from the CRA's Annex V (declaration)
   and Annex VII (technical notes).
4. **Reporting**: a few lines in the same file: only if a hole **in the
   game** is actively exploited, Nick reports it on ENISA's single
   reporting platform, within its deadlines (early warning in 24 hours,
   a notification in 72 hours, a final report later), with the link.
   Nothing to report otherwise.
5. **A small ticket for the parts list** (step 6).
- `docs/ROADMAP.md`'s release-work list names 0938.

**Out (do not do):**
- No lawyer, no paid service, no paid security scan, no security team,
  no outside assessment. If one is needed, stop and ask (above).
- No change to the game's rules, screens or saves beyond the contact
  line of step 3.
- Uploading the SBOM with each release (step 6's ticket).
- The engine's own CRA page and SBOM: engine#2846, in the engine's
  repository (AGENTS.md: never write engine code here).
- The title's trademark (0906) and the store pages themselves (0901,
  0943).
- No legal conclusion stated as certain: say what the CRA says and what
  was done.

## Implementation steps

1. Ask Nick the two questions in *Nick input* (`ask-nick`) unless his
   answers are already in `docs/design/` or `docs/decisions.md`.
2. Read the CRA's Article 13 (manufacturers' duties), Article 14
   (reporting), Article 32 (conformity assessment), Annex I (essential
   requirements), Annex III/IV (important and critical products), Annex
   V and VII, from EUR-Lex. Check the game isn't in Annex III or IV; if
   it is, or anything else here stops being minimal, stop and ask (above).
3. Store pages: if 0943 or 0901 is done, write the contact line in
   `docs/release/eu-cra.md` for Nick to paste on that store page (say
   so in the PR's `Nick input:` line); if not, add a line to the open
   ticket's scope saying its store text carries the contact.
4. Write `docs/release/eu-cra.md`: the steps above, the declaration, the
   technical notes, the reporting lines, the support period's end date,
   and the date and source of each CRA fact.
5. Add 0938 to `docs/ROADMAP.md`'s release-work list.
6. File the parts-list ticket (`write-ticket`): `release.yml` uploads the
   SBOM the export writes, `<folder>.cdx.json`, beside each package's
   other files, a dry run's artifacts show it, and the technical notes
   name it in place of `NOTICES.txt`. It is `blocked_by`
   `engine#2846` unless the pin already has that, and due before
   **2027-12-11**.

## Acceptance criteria

- [ ] Nick's two answers (support period, contact) are in
      `docs/release/eu-cra.md`, or his answer to the stop-and-ask, with
      what follows from it.
- [ ] The parts-list ticket exists, with its 2027-12-11 due date, and the
      technical notes say the parts list is `NOTICES.txt` until it lands.
- [ ] The security contact is on each store page's text or the open
      store ticket's scope (0901, 0943), or in the game.
- [ ] `docs/release/eu-cra.md` holds the self-assessed declaration, the
      technical notes, the support period with its end date, and the
      ENISA reporting lines, each CRA fact with its source.
- [ ] No step needed a lawyer, a paid service or an outside assessment,
      or Nick was asked and his answer is recorded.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (a document). Gates still run.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
