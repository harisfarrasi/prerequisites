use leptos::mount::mount_to_body;
use leptos::prelude::*;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::collections::HashMap;
use std::rc::Rc;

/// Every icon the tree uses, as one inline sprite: no network request per icon.
const SPRITE: &str = include_str!("../icons.svg");

/// One node of a classification tree: the official code as `id`, the keyword as
/// `title`, and the codes it sits under in `requires`. For classification trees
/// the edge means "is a subfield of"; the edge kind is declared in the data file.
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

/// parent id -> its children, shared by every branch of the rendered tree.
type Kids = Rc<BTreeMap<String, Vec<Node>>>;

/// Render one keyword and, under it, its children in a wrapper that animates
/// its own height. The wrapper is always in the DOM; only its grid row changes,
/// so opening a branch never moves the lines above it.
fn subtree(
    node: &Node,
    kids: &Kids,
    icons: &HashMap<String, String>,
    open: RwSignal<BTreeSet<String>>,
) -> AnyView {
    let children: Vec<Node> = kids.get(&node.id).cloned().unwrap_or_default();
    let has_children = !children.is_empty();
    let id_for_class = node.id.clone();
    let id_for_click = node.id.clone();
    let title = node.title.clone();
    let class = if has_children { "k" } else { "k leaf" };
    let icon = icons.get(&node.id).cloned().unwrap_or_default();
    let icon_html = if icon.is_empty() {
        String::new()
    } else {
        format!("<use href=\"#i-{icon}\"/>")
    };

    let child_views: Vec<AnyView> = children
        .iter()
        .map(|child| subtree(child, kids, icons, open))
        .collect();

    let nested = if has_children {
        view! {
            <div class="kids" class:open=move || open.get().contains(&id_for_class)>
                <div class="inner">{child_views.collect_view()}</div>
            </div>
        }
        .into_any()
    } else {
        ().into_any()
    };

    view! {
        <div class="row">
            <button
                class=class
                on:click=move |_| {
                    if has_children {
                        open.update(|set| {
                            if !set.remove(&id_for_click) {
                                set.insert(id_for_click.clone());
                            }
                        });
                    }
                }
            >
                <svg class="ic" viewBox="0 0 24 24" inner_html=icon_html></svg>
                <span>{title}</span>
            </button>
            {nested}
        </div>
    }
    .into_any()
}

#[component]
fn App() -> impl IntoView {
    let index: Index = serde_json::from_str(include_str!("../index.json")).expect("index.json");
    let tree: Tree =
        serde_json::from_str(include_str!("../isced-f-2013.json")).expect("isced-f-2013.json");

    let mut children_of: BTreeMap<String, Vec<Node>> = BTreeMap::new();
    for node in &tree.nodes {
        for parent in &node.requires {
            children_of.entry(parent.clone()).or_default().push(node.clone());
        }
    }
    let kids: Kids = Rc::new(children_of);

    let roots: Vec<Node> = index
        .domains
        .iter()
        .filter_map(|domain| domain.root.as_ref())
        .filter_map(|root| tree.nodes.iter().find(|node| &node.id == root).cloned())
        .collect();

    let icons: HashMap<String, String> =
        serde_json::from_str(include_str!("../icons.json")).expect("icons.json");
    let open = RwSignal::new(BTreeSet::<String>::new());
    let kids_for_view = Rc::clone(&kids);

    view! {
        <div style="display:none" inner_html=SPRITE></div>
        <main id="tree">
            {roots
                .iter()
                .map(|node| subtree(node, &kids_for_view, &icons, open))
                .collect_view()}
        </main>
    }
}

fn main() {
    mount_to_body(App);
}
