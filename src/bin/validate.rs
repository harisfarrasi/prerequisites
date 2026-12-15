//! Data check for the map files. Run it with `cargo run --bin validate`.
//!
//! It refuses content fields on nodes, ids that no node defines, cycles, a
//! classification node with more than one parent, a domain that claims to be
//! mapped without a map behind it, and a map from another publisher that does
//! not carry its licence.
//! The build output for the page lives on the gh-pages branch; main holds sources only.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

fn main() {
    let mut errors: Vec<String> = Vec::new();
    let index: serde_json::Value = load("index.json", &mut errors);
    let domains = index["domains"].as_array().cloned().unwrap_or_default();
    if domains.is_empty() {
        errors.push("index.json: needs a non-empty domains array".into());
    }

    let mut seen: HashSet<String> = HashSet::new();
    let mut mapped = 0;
    let mut unmapped = 0;
    let mut host_ids: HashSet<String> = HashSet::new();

    for domain in &domains {
        let id = domain["id"].as_str().unwrap_or("");
        let where_ = format!("index.json domain {id:?}");
        if id.is_empty() {
            errors.push(format!("{where_}: needs a string id"));
        }
        if !seen.insert(id.to_string()) {
            errors.push(format!("{where_}: is listed twice"));
        }
        if domain["title"].as_str().unwrap_or("").is_empty() {
            errors.push(format!("{where_}: needs a string title"));
        }
        match domain["status"].as_str().unwrap_or("") {
            "not_mapped" => {
                unmapped += 1;
                if !domain["file"].as_str().unwrap_or("").is_empty() {
                    errors.push(format!("{where_}: is not_mapped but points at a file"));
                }
            }
            "mapped" => {
                mapped += 1;
                let file = domain["file"].as_str().unwrap_or("");
                let root = domain["root"].as_str().unwrap_or("");
                if file.is_empty() {
                    errors.push(format!("{where_}: is mapped but has no file"));
                    continue;
                }
                if root.is_empty() {
                    errors.push(format!("{where_}: is mapped but has no root"));
                }
                let data = load(file, &mut errors);
                let nodes = data["nodes"].as_array().cloned().unwrap_or_default();
                if data["edge"].as_str() == Some("is_a_subfield_of")
                    && !root.is_empty()
                    && !nodes.iter().any(|n| n["id"].as_str() == Some(root))
                {
                    errors.push(format!("{where_}: root {root:?} is not a node in {file}"));
                }
                let (n, e) = check_map(file, &data, &mut errors);
                println!("{}: {} nodes, {} edges", domain["id"].as_str().unwrap_or(""), n, e);
                for node in &nodes {
                    if let Some(id) = node["id"].as_str() {
                        host_ids.insert(id.to_string());
                    }
                }
            }
            other => errors.push(format!("{where_}: status must be \"mapped\" or \"not_mapped\", got {other:?}")),
        }
    }

    let isced_nodes: Vec<String> = fs::read_to_string("isced-f-2013.json")
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|data| {
            data["nodes"].as_array().map(|nodes| {
                nodes
                    .iter()
                    .filter_map(|n| n["id"].as_str().map(str::to_string))
                    .collect()
            })
        })
        .unwrap_or_default();

    let mut mappings = 0;
    if Path::new("mappings.json").exists() {
        let manifest: serde_json::Value = load("mappings.json", &mut errors);
        let edge = manifest["edge"].as_str().unwrap_or("");
        if edge != "detailed_by" {
            errors.push(format!("mappings.json: edge must be \"detailed_by\", got {edge:?}"));
        }
        for map in manifest["mappings"].as_array().cloned().unwrap_or_default() {
            mappings += 1;
            let from = map["from"].as_str().unwrap_or("");
            let class = map["classification"].as_str().unwrap_or("");
            let where_ = format!("mappings.json {from:?} -> {class:?}");
            let file = map["file"].as_str().unwrap_or("");
            if file.is_empty() {
                errors.push(format!("{where_}: needs a file"));
                continue;
            }
            let data = load(file, &mut errors);
            let licence = data["_licence"]["licence"].as_str().unwrap_or("");
            if licence.is_empty() {
                errors.push(format!("{file}: a map from another publisher must carry its licence in _licence"));
            }
            let (n, e) = check_map(file, &data, &mut errors);
            let root = map["root"].as_str().unwrap_or("");
            if !data["nodes"]
                .as_array()
                .map(|nodes| nodes.iter().any(|x| x["id"].as_str() == Some(root)))
                .unwrap_or(false)
            {
                errors.push(format!("{where_}: root {root:?} is not a node in {file}"));
            }
            if !host_ids.contains(from) {
                errors.push(format!("{where_}: host node {from:?} is not in any map a domain loads"));
            }
            println!("{class}: {n} nodes, {e} edges, licence {licence}");
        }
    }
    // icons: one per node, never the same icon twice, and every icon must exist in the sprite.
    if Path::new("icons.json").exists() {
        let icons: serde_json::Value = load("icons.json", &mut errors);
        let sprite = fs::read_to_string("icons.svg").unwrap_or_default();
        let mut used: HashMap<String, String> = HashMap::new();
        let mut missing: Vec<String> = Vec::new();
        let mut unknown: Vec<String> = Vec::new();
        let mut mapped_icons = 0usize;
        for (node_id, value) in icons.as_object().cloned().unwrap_or_default() {
            let icon = value.as_str().unwrap_or("").to_string();
            if icon.is_empty() {
                missing.push(node_id);
                continue;
            }
            if !sprite.contains(&format!("id=\"i-{icon}\"")) {
                unknown.push(icon.clone());
            }
            if let Some(first) = used.insert(icon.clone(), node_id.clone()) {
                errors.push(format!(
                    "icons.json: {icon:?} is used by both {first:?} and {node_id:?}"
                ));
            }
            mapped_icons += 1;
        }
        for node in &isced_nodes {
            if !icons.get(node).is_some() {
                missing.push(node.clone());
            }
        }
        for icon in &unknown {
            errors.push(format!("icons.json: {icon:?} is not a symbol in icons.svg"));
        }
        if !missing.is_empty() {
            errors.push(format!("icons.json: no icon for {} node(s), first {:?}", missing.len(), missing.first()));
        }
        println!("{mapped_icons} icons, {} unique, sprite {} bytes", used.len(), sprite.len());
    }

    println!("{mappings} mappings from other classifications");
    println!("{} domains, {} mapped, {} not mapped", domains.len(), mapped, unmapped);

    if !errors.is_empty() {
        eprintln!("\nFAILED");
        for error in &errors {
            eprintln!(" - {error}");
        }
        std::process::exit(1);
    }
    println!("\nOK: index and maps agree; every map is acyclic, has no dangling ids and carries no content fields.");
}

fn load(path: &str, errors: &mut Vec<String>) -> serde_json::Value {
    match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str(&text) {
            Ok(value) => value,
            Err(error) => {
                errors.push(format!("{path}: cannot be parsed: {error}"));
                serde_json::Value::Null
            }
        },
        Err(error) => {
            errors.push(format!("{path}: cannot be read: {error}"));
            serde_json::Value::Null
        }
    }
}

fn check_map(file: &str, data: &serde_json::Value, errors: &mut Vec<String>) -> (usize, usize) {
    if data["id"].as_str().unwrap_or("").is_empty() {
        errors.push(format!("{file}: map needs a string id"));
    }
    if data["title"].as_str().unwrap_or("").is_empty() {
        errors.push(format!("{file}: map needs a string title"));
    }
    match data["edge"].as_str().unwrap_or("") {
        "prerequisite" | "is_a_subfield_of" => {}
        other => errors.push(format!("{file}: edge must be prerequisite or is_a_subfield_of, got {other:?}")),
    }
    let nodes = data["nodes"].as_array().cloned().unwrap_or_default();
    if nodes.is_empty() {
        errors.push(format!("{file}: map needs a non-empty nodes array"));
        return (0, 0);
    }
    let mut ids: HashSet<String> = HashSet::new();
    for node in &nodes {
        let id = node["id"].as_str().unwrap_or("");
        let where_ = format!("{file} node {id:?}");
        if let Some(object) = node.as_object() {
            for key in object.keys() {
                if !matches!(key.as_str(), "id" | "title" | "requires") {
                    errors.push(format!("{where_}: has field {key:?}; a node may only carry id, title, requires"));
                }
            }
        }
        if id.is_empty() {
            errors.push(format!("{where_}: needs a string id"));
        }
        if node["title"].as_str().unwrap_or("").is_empty() {
            errors.push(format!("{where_}: needs a string title"));
        }
        if !node["requires"].is_array() {
            errors.push(format!("{where_}: needs a requires array"));
        }
        if !ids.insert(id.to_string()) {
            errors.push(format!("{where_}: is defined twice"));
        }
    }
    let mut edges = 0;
    let mut parents: HashMap<String, Vec<String>> = HashMap::new();
    for node in &nodes {
        let id = node["id"].as_str().unwrap_or("").to_string();
        let requires: Vec<String> = node["requires"]
            .as_array()
            .map(|list| list.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        for need in &requires {
            edges += 1;
            if need.is_empty() {
                errors.push(format!("{file} node {id}: requires a non-string id"));
            } else if !ids.contains(need) {
                errors.push(format!("{file} node {id}: requires {need:?}, which no node defines"));
            } else if need == &id {
                errors.push(format!("{file} node {id}: requires itself"));
            }
        }
        if data["edge"].as_str() == Some("is_a_subfield_of") && requires.len() > 1 {
            errors.push(format!("{file} node {id}: is_a_subfield_of allows exactly one parent"));
        }
        parents.insert(id, requires);
    }
    // depth-first walk: an id reached while it is still open means a cycle
    let mut state: HashMap<String, u8> = HashMap::new();
    for start in parents.keys() {
        if state.get(start) == Some(&2) {
            continue;
        }
        let mut stack: Vec<(String, usize)> = vec![(start.clone(), 0)];
        state.insert(start.clone(), 1);
        while let Some((id, index)) = stack.pop() {
            let needs = parents.get(&id).cloned().unwrap_or_default();
            if index >= needs.len() {
                state.insert(id, 2);
                continue;
            }
            stack.push((id.clone(), index + 1));
            let next = needs[index].clone();
            match state.get(&next) {
                Some(&1) => errors.push(format!("{file}: cycle through {next:?} and {id:?}")),
                Some(_) => {}
                None => {
                    state.insert(next.clone(), 1);
                    stack.push((next, 0));
                }
            }
        }
    }
    (ids.len(), edges)
}
