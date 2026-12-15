# Prerequisites

A map of what you must know before what. The root is a list of domains; each mapped domain is a graph of nodes,
and every edge says "you need this first". There is no material here: no explanations, no lessons, no reading
list. The map is the product.

The analogy is the manuscript tradition: a *matn* is the base text, a *sharh* explains it, a *hashiyah* glosses
the explanation. Each layer presupposes the one under it. This repository only records the edges.

## What this is not

- Not a curriculum, a course, or a tutorial.
- Not a summary of any subject. The map tells you what to read first, not what to read.
- Not a mind map. You drill down: pick a domain, start at a root, open a node, follow the chain to something you
  can do today.
- Not a timeline. Depth is not duration.

## What is mapped

Only **software engineering** is filled in. The other domains are listed in `index.json` with
`"status": "not_mapped"` and carry no file, so the site shows them as "not mapped yet" instead of pretending.

## Layout

```
index.json                   the domain list: { id, title, status, file? }
software-engineering.json    one map: { id, title, version, nodes[] }
                             each node: { id, title, requires[] }
index.html                   the whole site: reads the JSON, no build step
validate.mjs                 checks the index and every mapped map
```

A node carries exactly three fields. `requires` holds ids of other nodes in the same map. `validate.mjs` fails on
a fourth field, a dangling id, a self-require, a cycle, a domain listed twice, a domain marked `mapped` without a
readable file, or a domain marked `not_mapped` that still points at one.

## Run it

```
node validate.mjs               # validate index.json and every mapped map
python3 -m http.server 8000     # then open http://localhost:8000
```

`fetch` needs an HTTP origin, so opening `index.html` from the filesystem will not load the JSON.

## Add a domain or fill one in

1. Write `<your-id>.json` with `id`, `title`, `version` and `nodes`.
2. In `index.json`, add the domain with `"status": "mapped"` and `"file": "<your-id>.json"`, or flip an existing
   `not_mapped` domain to `mapped` once its file exists.
3. Run `node validate.mjs`.
4. Open a pull request. Keep the edges defensible: if you cannot say why B needs A, the edge does not belong.

A child map is a fork: keep the format, replace the seed map with your own subject, and the site still works.

## License

MIT for the code and for the data. See `LICENSE`.
