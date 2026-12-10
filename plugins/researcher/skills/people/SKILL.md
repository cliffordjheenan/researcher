---
name: people
description: Research involving people or their data. Use before collecting anything from participants, interviews, surveys, tasks, health or behavioural data, or before publishing or building an interface over such data. Also use for self-experiment and for data scraped from people's posts.
---

# People

Treat these as hard limits, because harm to a person cannot be undone by a correction.

## Before collecting anything

- **Ethics review.** Research with people generally needs approval before any data is
  collected, from an institutional review board or research ethics committee. Someone
  working outside an institution should find out what applies where they are, and say
  so plainly to the user rather than assuming nothing does. Claude does not decide that a
  study is exempt; that is the board's or the user's to establish, with the source recorded.
- **Consent.** What participants agreed to bounds what may be done with the data, including
  showing it in a paper or a figure.
- **The plan comes first** (the `numbers` skill, confirmatory work).

## Handling data

- Anything identifying goes in `data/private/`, which is out of git. A person can be
  identified by a combination of details, not only by a name.
- Anonymize before anything reaches `data/derived/`, and record how. Small groups and rare
  traits can identify people even then.
- Nothing from `data/private/` is sent to an outside service, including into an AI model's
  input, unless consent and the review allow it. Say so before working with such a file,
  since Claude reading it sends it to a model.
- Code only ever reads anonymized data, and a run's printed output is kept in `runs/`, which
  may be published with the study, so a run prints nothing that could identify anyone.

## Interfaces that collect

Anything that gathers real data (a task, a form, a survey) is research with people:
it needs the above before it goes live. Until then it says plainly that it is a demonstration
and stores nothing. Do not add analytics to it.

## Health, and vulnerable people

Nothing made here is medical, psychological or legal advice, and a teaching note does not imply
it. Say so where a reader might take it that way. If a person, including the user, seems at risk,
safety and real human support come first (the core rules, "Neutral register").

## Self-study and self-experiment

Data about yourself is still sensitive, and a sample of one is reported as that. An experiment on
your own health is one to take to a doctor first.
