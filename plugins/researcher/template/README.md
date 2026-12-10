# (the study's title)

(The question, in two or three sentences, as `CLAUDE.md` states it.)

(Author, ORCID.)

## Papers

| Folder | Title |
|---|---|

## Claims

`claims.md` lists every claim with its status -- `proved`, `computed`, `derived` or `stated` -- and names its evidence.
`review/` holds the referee checks.

## Reproducing

- Computations: `cargo test --release -p <crate> --test <name> -- --nocapture` from `compute/`, for the test a claim
  or paper names. Outputs the papers cite are in `runs/`.
- Proofs: `lake exe cache get`, then `lake build`, in `compute/lean/`.

## Use of AI

See `AI-DISCLOSURE.md`.

## Licence

Code under MIT (`LICENSE`); papers and writing under CC BY 4.0 (`papers/LICENSE.md`). How to cite: `CITATION.cff`.
