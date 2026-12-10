---
name: session-close
description: Files the session's journal entry and updates handoff.md. Use when the user says to wrap up, close, end or hand off the session, or asks to file the journal.
---

# Session close

1. **Audit first.** Check each status claim against output actually seen this session: a result against `runs/`, anything
   shown working against the check that showed it. With no run in the log it files as `open`, whatever was said in
   conversation.

2. **Append to the open journal volume,** the highest-numbered `journals/journal-NN.md`. Never edit earlier entries; a
   correction is a new entry. Add the entry's anchor to `journals/journal-index.md`. Past about 400 lines, start a new volume
   and mark the old one closed in the index.

   ```
   ## YYYY-MM-DD -- <subject>

   Three sentences at most: what was made, found or decided; for a computed result, the numbers with the parameters that
   produced them and the label.

   - <path> -- one clause on what it holds now
   ```

   What earns a line is what exists nowhere else: numbers with their parameters, negative results, a framing dropped and why,
   a decision the user made. Not a recital of the changes, and no word of passing for output not seen.

3. **Update `handoff.md`.** Current state is rewritten from scratch: the open line, the next task, anything blocked, a pointer
   to the entry just filed. Standing decisions carry forward, one short paragraph each with its date; one the user reversed moves
   to `.archive/` with a line in `.archive/PENDING-USER-REVIEW.md`.

4. If the destination (`CLAUDE.md`) requires disclosure of AI use, check the journal records enough to write it.

5. Confirm in one line: the entry, and the next task.
