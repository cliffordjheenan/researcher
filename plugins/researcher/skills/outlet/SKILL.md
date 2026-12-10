---
name: outlet
description: Makes a writing skill for one publication or venue -- a journal, a preprint server, a book style, a blog -- from that outlet's own author guidelines, so a draft takes its form. Use when the user names where a result will be published, or asks for a paper to be written for a particular journal, series or site.
---

# A writing skill for an outlet

How a result is reached and checked is the same whatever it is written for; only the write-up changes. Each outlet's
form is made into a skill once, when the study first writes for it, from the outlet's own pages -- never from what
the agent remembers of its style, since guidelines change.

## Making one

1. **Find the outlet's own guidance**: its author or submission guidelines, its template or class file, its policy on
   AI use and disclosure, its reference style. Record each page's URL and the date read.
2. **Take from it what shapes a draft**: structure and sections, length limits, the abstract's form, figure and table
   rules, the reference style with an example, the class or template file and how to build with it, how it wants
   tools and AI disclosed, anything it refuses.
3. **Write the skill** as `.claude/skills/<outlet>/SKILL.md` in the study (or in the plugin, if it serves every
   study): a name, a description saying when to use it, then the rules above, each with the guideline page it came
   from. Include a template file only from the outlet's own source.
4. **Mark what the guidelines do not say** rather than filling it in.
5. **Try it**: set a short section of the draft with it and build it the way the outlet will.

The study's paper rule still applies under any outlet's form: the tool and computational resource disclosure,
attribution, references checked, the paper pointing to the code rather than restating it. If an outlet's form leaves no
place for one of these, say so to the user before submitting.

## Already made

- `macmillan` -- a paper set as a Macmillan mathematical book of the 1870s, after W. K. Clifford's *Elements of
  Dynamic* (1878).
