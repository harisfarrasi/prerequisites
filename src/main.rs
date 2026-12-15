use leptos::prelude::*;
use leptos::mount::mount_to_body;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

/// One node of a classification tree: an id (the official code), its title,
/// and the ids it sits under. For classification trees the edge is
/// "is a subfield of"; the edge kind is declared in the data file itself.
#[derive(Clone, Debug, Deserialize)]
struct Node {
    id: String,
    title: String,
    #[serde(default)]
    requires: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct Field {
    id: String,
    title: String,
    #[serde(default)]
    root: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct Index {
    domains: Vec<Field>,
}

#[derive(Clone, Debug, Deserialize)]
struct Tree {
    nodes: Vec<Node>,
}

/// One rendered line: id, keyword, depth, whether it has children.
type Row = (String, String, usize, bool);

fn flatten(
    nodes: &[Node],
    kids: &BTreeMap<String, Vec<Node>>,
    open: &BTreeSet<String>,
    depth: usize,
    out: &mut Vec<Row>,
) {
    for node in nodes {
        let has_children = kids.get(&node.id).map(|v| !v.is_empty()).unwrap_or(false);
        out.push((node.id.clone(), node.title.clone(), depth, has_children));
        if has_children && open.contains(&node.id) {
            if let Some(children) = kids.get(&node.id) {
                flatten(children, kids, open, depth + 1, out);
            }
        }
    }
}

#[component]
fn App() -> impl IntoView {
    let index: Index = serde_json::from_str(include_str!("../index.json")).expect("index.json");
    let tree: Tree = serde_json::from_str(include_str!("../isced-f-2013.json")).expect("isced-f-2013.json");

    let mut kids: BTreeMap<String, Vec<Node>> = BTreeMap::new();
    for node in &tree.nodes {
        for parent in &node.requires {
            kids.entry(parent.clone()).or_default().push(node.clone());
        }
    }
    let roots: Vec<Node> = index
        .domains
        .iter()
        .filter_map(|d| d.root.as_ref())
        .filter_map(|root| tree.nodes.iter().find(|n| &n.id == root).cloned())
        .collect();

    let open = RwSignal::new(BTreeSet::<String>::new());
    let roots_for_rows = roots.clone();
    let kids_for_rows = kids.clone();

    let rows = Memo::new(move |_| {
        let expanded = open.get();
        let mut out: Vec<Row> = Vec::new();
        flatten(&roots_for_rows, &kids_for_rows, &expanded, 0, &mut out);
        out
    });

    view! {
        <main id="tree">
            {move || {
                rows.get()
                    .into_iter()
                    .map(|(id, title, depth, has_children)| {
                        let click_id = id.clone();
                        let class = if has_children { "k" } else { "k leaf" };
                        let row_class = if depth > 0 { "row n" } else { "row" };
                        let style = format!("padding-left:{}px", depth * 18);
                        view! {
                            <div class=row_class style=style>
                                <button
                                    class=class
                                    on:click=move |_| {
                                        if has_children {
                                            open.update(|set| {
                                                if !set.remove(&click_id) {
                                                    set.insert(click_id.clone());
                                                }
                                            });
                                        }
                                    }
                                >
                                    {title}
                                </button>
                            </div>
                        }
                    })
                    .collect_view()
            }}
        </main>
    }
}

fn main() {
    mount_to_body(App);
}
