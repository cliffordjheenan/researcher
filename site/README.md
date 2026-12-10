# Researcher's site

A website for your studies: each study's question, its papers, its claims and how far each has been checked, and every
file behind them, readable in the browser. It reads each study's release from GitHub, so the site always shows what you
published.

It is the studies part of [cliffordjh.com/researcher](https://www.cliffordjh.com/researcher), made to be your own.

## What you need

- Node.js 20.19 or 22.12 or later (Vite's own requirement).
- A study made with Researcher, in its own GitHub repository, with a release tag (for example `v1.0`).

## Add your studies

Copy the entry in `studies.example.json` into `studies.json`, one entry for each study, and change it to yours:

| Field | What it is |
|---|---|
| `slug` | The study's address on the site: `/my-study`. |
| `title` | The title shown on the site. |
| `folder` | Where the study is on your computer. While you build the site, it reads the study from here, so you can see it before you publish. |
| `repo` | The study's GitHub repository: `your-github-name/my-study`. |
| `ref` | The release tag the site shows: `v1.0`. |
| `shown` | `true` to show the study on the published site. |
| `repoPublic` | `true` once the repository is public, to show a GitHub link. |
| `papers` | The folders in the study's `papers/` to list, in order. |
| `leaveOut` | Paths in the study to leave off the site. |

The site shows only what a study publishes: its papers, its code, its run logs, its derived data, its claims and its
reviews. It never shows a study's ideas, sources, handoff or journals. In run logs, your home folder is shown as `~`.

## Run it

```
npm install
npm run dev        the site, on your computer
npm run build      the site, built into dist/
```

## Put it on the web

Push this folder to a GitHub repository of its own, then import it in Vercel. `vercel.json` sends every address to the
site, so each study's page opens from a link.

If a study's repository is still private, give Vercel a GitHub token that can only read that repository's contents,
as `STUDIES_GITHUB_TOKEN` in the project's settings. Without one, the site reads only public repositories.

## Make it yours

- The site's name and the line under its title: `src/site.ts`.
- Colours and fonts: `src/index.css`, after the kit's theme. The interface is built with
  [ThriftyUI](https://www.thriftyui.com).
