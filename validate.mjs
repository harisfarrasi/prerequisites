#!/usr/bin/env node
// Validates index.json and every map it marks as mapped. No content fields, no dangling ids, no cycles,
// and no domain claiming to be mapped without a map file behind it.
import { readFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(fileURLToPath(import.meta.url));
const errors = [];
const fail = (where, message) => errors.push(`${where}: ${message}`);
const NODE_FIELDS = new Set(["id", "title", "requires"]);
const EDGES = new Set(["prerequisite", "is_a_subfield_of"]);
const STATUSES = new Set(["mapped", "not_mapped"]);

function checkMap(file, data) {
  if (typeof data?.id !== "string" || !data.id) fail(file, "map needs a string id");
  if (!EDGES.has(data?.edge)) fail(file, `edge must be one of ${[...EDGES].join(", ")}`);
  if (typeof data?.title !== "string" || !data.title) fail(file, "map needs a string title");
  if (!Array.isArray(data?.nodes) || data.nodes.length === 0) {
    fail(file, "map needs a non-empty nodes array");
    return { nodes: 0, edges: 0 };
  }
  const ids = new Set();
  for (const node of data.nodes) {
    const where = `${file} node ${JSON.stringify(node?.id)}`;
    for (const key of Object.keys(node ?? {})) {
      if (!NODE_FIELDS.has(key)) fail(where, `has field "${key}"; a node may only carry id, title, requires`);
    }
    if (typeof node?.id !== "string" || !node.id) fail(where, "needs a string id");
    if (typeof node?.title !== "string" || !node.title) fail(where, "needs a string title");
    if (!Array.isArray(node?.requires)) fail(where, "needs a requires array");
    if (ids.has(node?.id)) fail(where, "is defined twice");
    ids.add(node?.id);
  }
  let edges = 0;
  for (const node of data.nodes) {
    for (const need of node.requires ?? []) {
      edges += 1;
      if (typeof need !== "string" || !need) fail(`${file} node ${node.id}`, "requires a non-string id");
      else if (!ids.has(need)) fail(`${file} node ${node.id}`, `requires "${need}", which no node defines`);
      else if (need === node.id) fail(`${file} node ${node.id}`, "requires itself");
    }
  }
  if (data.edge === "is_a_subfield_of") {
    // A classification node is a subfield of exactly one parent, so a chain never forks upward.
    for (const node of data.nodes) {
      if ((node.requires ?? []).length > 1) fail(`${file} node ${node.id}`, "is_a_subfield_of allows exactly one parent");
    }
  }
  const byId = new Map(data.nodes.map((n) => [n.id, n]));
  const state = new Map();
  for (const node of data.nodes) {
    if (state.get(node.id) === "done") continue;
    const stack = [[node.id, 0]];
    state.set(node.id, "open");
    while (stack.length) {
      const frame = stack[stack.length - 1];
      const needs = byId.get(frame[0])?.requires ?? [];
      if (frame[1] >= needs.length) { state.set(frame[0], "done"); stack.pop(); continue; }
      const next = needs[frame[1]++];
      if (state.get(next) === "open") fail(file, `cycle through "${next}" and "${frame[0]}"`);
      else if (state.get(next) !== "done") { state.set(next, "open"); stack.push([next, 0]); }
    }
  }
  return { nodes: ids.size, edges };
}

const index = JSON.parse(readFileSync(join(root, "index.json"), "utf8"));
if (!Array.isArray(index.domains) || index.domains.length === 0) fail("index.json", "needs a non-empty domains array");
const seen = new Set();
let mapped = 0;
let unmapped = 0;
for (const domain of index.domains ?? []) {
  const where = `index.json domain ${JSON.stringify(domain?.id)}`;
  if (typeof domain?.id !== "string" || !domain.id) fail(where, "needs a string id");
  if (seen.has(domain?.id)) fail(where, "is listed twice");
  seen.add(domain?.id);
  if (typeof domain?.title !== "string" || !domain.title) fail(where, "needs a string title");
  if (!STATUSES.has(domain?.status)) fail(where, `status must be "mapped" or "not_mapped", got ${JSON.stringify(domain?.status)}`);
  if (domain?.status === "not_mapped") {
    unmapped += 1;
    if (domain.file) fail(where, "is not_mapped but points at a file");
    continue;
  }
  if (domain?.status === "mapped") {
    mapped += 1;
    if (typeof domain.file !== "string" || !domain.file) { fail(where, "is mapped but has no file"); continue; }
    if (typeof domain.root !== "string" || !domain.root) fail(where, "is mapped but has no root");
    let data;
    try {
      data = JSON.parse(readFileSync(join(root, domain.file), "utf8"));
    } catch (error) {
      fail(where, `is mapped but ${domain.file} cannot be read: ${error.message}`);
      continue;
    }
    if (data.edge === "is_a_subfield_of" && domain.root && !data.nodes.some((n) => n.id === domain.root)) {
      fail(where, `root "${domain.root}" is not a node in ${domain.file}`);
    }
    const { nodes, edges } = checkMap(domain.file, data);
    console.log(`${domain.id}: ${nodes} nodes, ${edges} edges`);
  }
}
// mappings.json: a classification published by someone else hangs on a node of a map a domain loads.
// Its licence lives in the file it points at, not here.
const MAP_EDGES = new Set(["detailed_by"]);
let mappings = 0;
try {
  const manifest = JSON.parse(readFileSync(join(root, "mappings.json"), "utf8"));
  if (!MAP_EDGES.has(manifest.edge)) fail("mappings.json", `edge must be one of ${[...MAP_EDGES].join(", ")}`);
  const hosts = [];
  for (const domain of index.domains ?? []) {
    if (domain.status !== "mapped" || !domain.file) continue;
    try { hosts.push(JSON.parse(readFileSync(join(root, domain.file), "utf8"))); } catch { /* reported above */ }
  }
  for (const map of manifest.mappings ?? []) {
    mappings += 1;
    const where = `mappings.json ${JSON.stringify(map?.from)} -> ${JSON.stringify(map?.classification)}`;
    if (typeof map?.file !== "string" || !map.file) { fail(where, "needs a file"); continue; }
    let data;
    try { data = JSON.parse(readFileSync(join(root, map.file), "utf8")); }
    catch (error) { fail(where, `cannot read ${map.file}: ${error.message}`); continue; }
    if (!data._licence?.licence) fail(map.file, "a map from another publisher must carry its licence in _licence");
    const { nodes, edges } = checkMap(map.file, data);
    if (!data.nodes.some((n) => n.id === map.root)) fail(where, `root "${map.root}" is not a node in ${map.file}`);
    if (!hosts.some((host) => host.nodes.some((n) => n.id === map.from))) {
      fail(where, `host node "${map.from}" is not in any map a domain loads`);
    }
    console.log(`${map.classification}: ${nodes} nodes, ${edges} edges, licence ${data._licence.licence}`);
  }
} catch (error) {
  if (error.code !== "ENOENT") fail("mappings.json", error.message);
}
console.log(`${mappings} mappings from other classifications`);
console.log(`${index.domains.length} domains, ${mapped} mapped, ${unmapped} not mapped`);
if (errors.length) {
  console.error("\nFAILED");
  for (const error of errors) console.error(" - " + error);
  process.exit(1);
}
console.log("\nOK: index and maps agree; every map is acyclic, has no dangling ids and carries no content fields.");
