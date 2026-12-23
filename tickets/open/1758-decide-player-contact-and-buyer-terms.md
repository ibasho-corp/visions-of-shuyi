---
id: "1758"
title: "Decide: where a player reports a bug or asks for help, and what the packaged text says a buyer may do"
type: design-decision
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["0901", "0943"]
nick_input: decision
completed:
---

# 1758 — Decide: where a player reports a bug or asks for help, and what the packaged text says a buyer may do

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Two gaps in the
text that ships in every package:

- **No contact.** Every build writes a crash report and a log, and
  `docs/session-records.md` says a player "sends the newest
  `crash-*.ron` and `logs/latest.log`", but nothing a player sees says
  where to. The packaged README (`assets-src/package/README.txt`) names
  no contact and no folder. `LICENSE` section 10 names one, a GitHub account,
  for commercial licensing only. The title's notice says only that a report was
  saved: no path and no menu item, by Nick's choice
  (`docs/design/crash-reports.md`, rule 2), and that stays. 0947 plans for
  "crash reports watched" with no channel they would arrive by.
- **No line that a buyer may play.** Every package ships `LICENSE`
  (`shuyi.ron`, `export.beside`), and the README sends the player to it
  "for what you may and may not do with this copy". Its section 2 grants
  nothing beyond sections 3 (study, "to learn from it"), 4 (mods) and 4A
  (videos and streams). Sections 4 and 4A assume a legitimately obtained
  copy, but none says a buyer may install and play the game. The practical
  risk is small and the stores' own terms may cover it (not checked): this
  is a wording fix. Only Nick changes `LICENSE` (AGENTS.md rule 6).

Seen in the same README: its macOS line says to open
`visions-of-shuyi.app`, but the package holds `Visions of Shuyi.app`
(`app_folder` in `scripts/check-release-package.sh`).

0938 asks Nick for a **security** contact. Ask it in the same message, so
he is asked for addresses once.

## Nick input

**Decision** (the `ask-nick` skill, one message, asked before building):

1. **Where do players write when something goes wrong?**
   - **A. An email address on the company's domain.** One place for Steam
     and itch.io buyers, and private: a log can hold a file path with the
     player's account name. Downside: he has to create the mailbox and
     read it, and players can't see each other's answers.
   - **B. The Steam discussions board, plus an email.** Players answer
     each other and see known problems. Downside: two places to read, the
     board is public, so files must still go to the email.
   - **C. A Discord server, plus an email.** Quickest talk, and it builds a
     community. Downside: it needs moderating every day, and answers can't
     be found by a web search.
   - Or describe your own.
   - *Recommendation:* A now; the Steam board can be added when the page
     is up without changing the packages. Ask too who reads it and about
     how often: 0947 needs that.
2. **What should the packaged text say a buyer may do?** Say plainly that
   this is not legal advice and that a lawyer's look is his choice.
   - **A. A short new section in `LICENSE`:** whoever gets the game from a
     store we sell it on may install and play it for personal use, and
     the demo's players may play the demo. One file. Downside: a buyer
     still opens a page written for people reading the source code.
   - **B. A separate short `PLAYER-LICENSE.txt` in the packages.** Easiest
     for a buyer to read. Downside: two texts to keep in agreement, and
     `LICENSE` needs one line that points to it.
   - **C. Leave it as it is.** No work. Downside: the package goes on
     telling customers that their copy is for study.
   - Or describe your own.
   - *Recommendation:* A. Show him the exact draft text of A and B.
3. **0938's security-contact question**, if it is still open.

Building any of these is small (text files, and one export list for 2B); the
mailbox, board or server is a setup step for him.

## Scope

**In:**
- His answers and words in `docs/design/player-support.md`, with its row in
  `docs/design/README.md` and a link from `docs/design/crash-reports.md`.
- A "Something went wrong?" part in `assets-src/package/README.txt`: the
  folder for each system, the two files to send (the newest
  `crash-*.ron`, and `latest.log` in `logs`), that a log can hold the
  account name, and the contact. On the web there are no files: say what
  happened, and in which browser. The macOS line names the right `.app`.
- `docs/release/support.md` (a new folder if 0943 or 0938 hasn't made it):
  the same text for the store pages, and who reads the contact, how often.
- The license wording he picks, exactly as he approved it, and the README's
  last paragraph to match. For B, the new file in `shuyi.ron`'s
  `export.beside` and `disclosure.allowed_files` (which lists files twice,
  for macOS's Resources folder), and in `beside()` of
  `scripts/check-release-package.sh`.
- Open tickets: 0943 and 0901 (the support contact on each page), 0947
  (launch week: this channel, who reads it), 0946 (its streaming
  guidelines quote `LICENSE` section 4A, which already allows monetized
  videos and streams), and 0938 if question 3 was answered.

**Out (do not do):**
- The title notice, or a path or button on any screen.
- Creating a mailbox, server or board, or answering a player (Nick).
- Sending anything from the game by itself: it never does.
- Any license change he didn't approve word for word; third-party licenses.
- The rest of the EU steps (0938) and the store pages (0901, 0943).

## Implementation steps

1. Read `LICENSE`, the packaged README, `docs/session-records.md` (*Crash
   reports*, *The log file*: the folders) and `docs/design/crash-reports.md`.
   Check the folders against the code's storage names before copying them.
2. Draft both license texts, then ask Nick. Section 2's list of sections
   ("sections 3, 4 and 4A") must name the new one if he picks A.
3. Wait for the contact to exist (his word) before it goes in a file.
4. Write the README part, `support.md` and the design file; make the
   license change.
5. Edit the open tickets above. Any done by then: fix the file it wrote.

## Acceptance criteria

- [ ] `docs/design/player-support.md` has both answers in Nick's words.
- [ ] The packaged README names the folder for Windows, macOS and Linux, the two files and the contact, and the `.app` by its real name; `docs/release/support.md` says the same about reporting.
- [ ] `LICENSE` (or the new file) holds exactly the text Nick approved, or is unchanged if he picked C; no line of the README contradicts it.
- [ ] For B: a release dry run's package holds the file and `scripts/check-release-package.sh` passes on each target.
- [ ] 0901, 0943, 0946 and 0947 name the contact or section 4A as above (or, for one already done, the file it wrote does).
- [ ] No game system changes (no GDD edit).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None in code. The release workflow's dry run (`docs/releasing.md`) checks
  the package's file list if a file was added.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
