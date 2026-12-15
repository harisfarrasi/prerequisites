# Prerequisites

A map of what you must know before what. One page, one tree of keywords: click a
keyword to open the level under it, click again to close it.

The site is a Rust program compiled to WebAssembly and run in the browser. There
is no server and no build service: the compiled files live in `docs/` and GitHub
Pages serves that folder straight from the branch.

## Why Rust

The tree is data, but the page is code: it holds which keywords are open and
redraws the lines under them. Writing that in Rust means the data model and the
drawing code are checked by the compiler, and the same source can be read as a
worked example of a small browser app.

Framework: **Leptos 0.8** in client-side mode. For a single page with one
component tree and no router, server functions or data fetching, Leptos needs
the least machinery; Dioxus brings its own CLI and full-stack runtime, which
this page never uses.

## Layout

```
Cargo.toml          the crate: Leptos, serde, serde_json
src/main.rs         the whole app (data types, tree flattening, one component)
index.html          the trunk template: page shell and all styling
index.json          which domains the page shows, and the root node of each
isced-f-2013.json   the nodes and the edges between them
validate.mjs        data check: `node validate.mjs`
docs/               build output, committed on purpose (see below)
```

`src/main.rs` reads the two JSON files at compile time with `include_str!`, so
the page ships with its data inside the binary and makes no network requests.

### The Rust side

```rust
struct Node { id: String, title: String, requires: Vec<String> }
struct Field { id: String, title: String, root: Option<String> }
struct Index { domains: Vec<Field> }
```

`Node` mirrors the schema exactly: the official code as `id`, the keyword as
`title`, and the parents in `requires`. The kind of edge is declared in the data
file (`"edge": "is_a_subfield_of"`), not in the code, so a prerequisite edge and
a classification edge can never be confused.

The app turns the flat node list into a parent-to-children map once, then walks
the open set to produce the visible lines. One signal holds the set of open ids;
one memo recomputes the lines when it changes; clicking a keyword toggles its id.

## Build it again

Rust and the WebAssembly target are the only requirements; trunk downloads the
matching wasm-bindgen and wasm-opt for you.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk

trunk build --release --dist docs --public-url /prerequisites/
```

`docs/` is committed because Pages serves the branch, not a build. After a
rebuild, commit the changed files in `docs/` along with any source change.

Then check the data:

```sh
node validate.mjs
```

The build uses `/prerequisites/` as its base path because that is where GitHub
Pages serves it. To look at it locally, either serve the folder from a parent
directory that has a `prerequisites/` folder inside it, or rebuild for local use
with `--public-url /` and open `docs/index.html` through a local server.

## Licences

This repository mixes licences, and each file says which one applies to it.

- The project's own work (the Rust code in `src/`, the page template, `validate.mjs`,
  the README) is MIT, as in `LICENSE`.
- Every classification taken from someone else keeps its own licence. `sources.json`
  is the registry: one entry per classification with publisher, licence, link and
  whether this repository may redistribute it. A classification is imported only
  when its licence allows it, and its data file carries the licence and the
  attribution in its own header.
- Classifications whose licence does not allow redistribution are recorded in
  `sources.json` as `external_only` and nothing is copied from them. That is why
  some branches stop at ISCED-F instead of going deeper.

## Where the tree comes from


The domains are the broad fields of **ISCED-F 2013** (UNESCO Institute for
Statistics, *International Standard Classification of Education: Fields of
Education and Training 2013*, Appendix I, <https://unesdoc.unesco.org/ark:/48223/pf0000235049>).
All three levels it defines are here, verbatim as codes and titles: 12 broad
fields, their 58 narrow fields, and the 149 detailed fields below them. The
codes are the ids and are not shown on the page.

Every edge in this file is a classification edge: a narrow field *is a subfield
of* its broad field. That is not the same claim as "you must know this before
that", which is why the edge kind is part of the file.

ISCED-F stops at the detailed field, so this tree stops there too. Anything
deeper has to come from the standard of the field itself (MSC for mathematics,
ACM CCS for computing, MeSH for medicine), which is a separate step. Nothing is
invented to fill a gap.

## Sources

The registry in `sources.json` holds the same facts with the evidence for each
licence. The short version:

| Classification | Publisher | Licence | Status here |
| --- | --- | --- | --- |
| ISCED-F 2013 | UNESCO Institute for Statistics | CC BY-SA 3.0 IGO | imported |
| MSC 2020 | Mathematical Reviews and zbMATH Open | CC BY-NC-SA | imported, non-commercial only |
| MeSH | U.S. National Library of Medicine | NLM terms, attribution | planned |
| PhySH | American Physical Society | CC0 1.0 | planned |
| UNESCO Thesaurus | UNESCO | CC BY-SA 3.0 IGO | planned |
| ACM CCS 2012 | ACM | permission to republish required | external only |
| ICD-11 | WHO | CC BY-ND 3.0 IGO (no derivatives) | external only |
| APA Thesaurus | APA | proprietary | external only |
| AGRIS | FAO | no licence stated | external only, unverified |
| JEL | AEA | no licence stated | external only, unverified |

Links for each row are in `sources.json`.
