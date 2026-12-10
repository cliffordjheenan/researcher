---
name: models
description: Makes an interactive model or data view of something in the study -- a plot to explore, a simulation to run, a diagram to turn -- as one page in models/<name>/, shown in Researcher's window. Use when the user asks to see, visualize, plot, chart, map, animate or model something on screen. Not for a paper's figures (the publish skill).
---

# Models

A model is one page, `models/<name>/index.html`, that the user opens in the window to look at and play with. It is for
the screen; a paper's figure is made separately for print (the `publish` skill).

## What it shows

Choose the view from the data's shape and the question, not from habit: things over time (a time series), in space (a
grid, a map, a 3D scene only when depth matters), compared across two lists (a matrix, a heatmap), connected (a
network), nested (a tree), spread (a distribution showing the data, not only its mean), claims and objections (an
argument map). Then say on the page what the view hides: a mean hides spread; a layout can imply distances that mean
nothing; 3D can hide points behind others.

## The page

- **One folder, one page.** `models/<name>/index.html`, with any script or style it needs beside it in the folder. It
  loads nothing from the internet: a library it uses is copied into the folder, its version and licence noted at the
  top of the page.
- **The study's own numbers.** It reads data with `fetch('../../data/derived/<file>')` or a run's output, never a copy
  typed into the page. Work too heavy for a page runs in `compute/` and writes a results file the page reads; the
  caption says it was computed earlier, with what.
- **Its top says what it is.** A comment at the top of `index.html`: what it shows, what kind it is -- `data` (drawn
  from the study's files), `simulation` (computed from a model, not measured) or `illustration` (a diagram, not data)
  -- what it reads, and its sources by key and place. The page shows the kind and a one-line caption beside the view,
  so a viewer knows what they are looking at.
- **Readable.** Axes and units labelled; colour never the only way a difference is shown; a text alternative for the
  view (`role="img"` and `aria-label`, or a table of the numbers beside it).

## Checking it

Open it in the window and look: the numbers it shows match the file it reads, and its controls do what their labels
say. The user opens a model by clicking its `index.html` in the window's file tree: the window serves the page
itself. Do not tell the user to start a web server (`python3 -m http.server` or the like) or to open the file in a
browser. A model is not evidence: a result it shows is a claim only once a test or run in `compute/` carries it.
