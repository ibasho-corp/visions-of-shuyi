---
id: "0946"
title: "A press kit and a list of creators to send the demo to"
type: research
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["0941", "0942", "0943"]
nick_input: decision
completed:
---

# 0946 — A press kit and a list of creators to send the demo to

## Context

In the research of 2026-12-20
([`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md)),
creator videos and clips drove 5–6 of the 17 successful launches, and
Slotbound's solo developer said his own posts had "virtually no effect"
until YouTubers found his demo. The report recommends emailing mid-size
tactics and roguelite YouTubers keys and a press kit about two months
before Next Fest, when the demo is out (0945).

**The list is private.** This repository is public. A file that gathers
about thirty named people's contacts, with notes on who gets a key, would
be copied from it, and removing it later wouldn't clear the history. So the
creator list and the outreach email live in the private repository's
`launch/`; the press kit's text and the streaming guidelines, published
anyway, stay here.

Amended 2026-12-22 (full audit): the creator list and the email template
moved to the private repository
([report](../../docs/research/2026-12-22-full-audit.md)).

The agent prepares; **Nick sends every message** (no mail, DM or form is
sent by an agent).

## Nick input

**Decision**: Nick approves the press kit's text and picks who on the
list gets a key and when.

## Scope

**In:**
- A press kit page (the presskit() layout: factsheet, description,
  history, features, trailer and screenshots, logo, credits, contact),
  hosted where 0939 said or as an itch.io page, with its pictures and
  trailer uploaded there, never from this repository (ADR-0146). Its
  text in `docs/release/press-kit.md`.
- `assets-private/launch/creators.md`, through the `content-change` skill (a
  private pull request and its pin file): about 30 creators who cover
  tactics RPGs, Fire Emblem-likes, pixel RPGs or roguelites, mid-size (about 10K–500K
  subscribers), with the channel, a recent relevant video, and their
  **public business contact only** (a channel's about page or a
  published business email). Nobody's private data.
- In the same private file, an outreach email template and a key-request
  reply, for Nick to send.
- Streaming guidelines (can they monetize videos; is the music safe to
  stream), checked against `docs/design/audio.md`'s Content ID decision
  and each track's licence, in `docs/release/streaming-guidelines.md`.

**Out (do not do):**
- Sending any message or key, or creating accounts.
- A creator's name or contact in a public file, a ticket, or a commit or
  pull request's text here.
- Paid promotion or paid creators.
- The demo itself (0945).

## Implementation steps

1. Read `assets-private/launch/plan.md` (0939) and 0943's page text.
2. Draft the press kit text; show Nick.
3. Research the creator list from public pages, straight into the private
   file; record each source.
4. Write the email template there, and the streaming guidelines here.
5. Open the private pull request and add its pin file to this PR.

## Acceptance criteria

- [ ] `docs/release/press-kit.md` and the hosted page exist; Nick approved the text.
- [ ] `assets-private/launch/creators.md` lists about 30 creators, each with a public source for the contact, and holds the email template and the key-request reply; its pin file is in this PR.
- [ ] No public file, commit or PR text names a creator on the list (search for a few of the names).
- [ ] `docs/release/streaming-guidelines.md` exists.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (docs only).

## Completion notes
