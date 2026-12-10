# Sources

What this study reads and cites, kept so a later session finds it on disk before searching for it.

- `references.bib` -- every source's full details, once (the `sources` skill). A file cites a key plus the exact
  place, `Euler1740, p. 128`.
- One folder a source, by field, authors and work:

      sources/<field>/<authors>/<work>/<work>.pdf     the file, when it is held
      sources/<field>/<authors>/<work>/notes.md       the notes, when a claim rests on it
      sources/<field>/<short-name>.md                 a source read elsewhere, its notes only

  Lowercase, words joined by hyphens; every author named, joined by `and`. A field folder is made when its first
  source arrives. A work used in two fields stays where it was first filed and is pointed at from the other.
- `searches/<question>.md` -- a search that was run: the queries verbatim, where, when, and what came back (the
  `sources` skill). `ai-policy.md` -- the policy on AI of where the work is headed, with its address.
- `notes.md` is written when a claim first rests on the source, not in a sweep: its full citation, the passages and
  equations the claim uses, verbatim with their places, what it is used for, and the date read (`_notes-template.md`).
  A source held without notes is normal: nothing has rested on it yet.

The files stay out of git (`.gitignore`) and are never published: most are other people's copyrighted work. The
notes are this study's own and are kept in git. Each study keeps its own sources; the shape is the same in every
study, so they can later be gathered into one library.
