use std::collections::HashMap;

use quick_xml::events::BytesStart;

use crate::limits;

const DEFINING: [&str; 7] = [
    "defs",
    "clipPath",
    "mask",
    "pattern",
    "filter",
    "linearGradient",
    "radialGradient",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Plain,
    Defining,
    ClipPath,
    Mask,
    Filter,
}

impl Kind {
    fn of(name: &str) -> Self {
        match name {
            "clipPath" => Self::ClipPath,
            "mask" => Self::Mask,
            "filter" => Self::Filter,
            name if DEFINING.contains(&name) => Self::Defining,
            _ => Self::Plain,
        }
    }

    fn weighed(self, amount: u32) -> u32 {
        match self {
            Self::ClipPath => times(amount, limits::SVG_CLIP_PATH_WEIGHT),
            Self::Mask => plus(amount, limits::SVG_MASK_WEIGHT),
            Self::Filter => plus(amount, limits::SVG_FILTER_WEIGHT),
            Self::Plain | Self::Defining => amount,
        }
    }
}

struct Node {
    kind: Kind,
    children: Vec<usize>,
    references: Vec<String>,
    paints: Vec<String>,
}

#[derive(Default)]
pub struct Tree {
    nodes: Vec<Node>,
    roots: Vec<usize>,
    open: Vec<usize>,
    ids: HashMap<String, usize>,
}

impl Tree {
    pub fn open(&mut self, element: &BytesStart) {
        let index = self.nodes.len();
        let mut references = Vec::new();
        let mut paints = Vec::new();
        for attribute in element.attributes().flatten() {
            match attribute.key.as_ref() {
                "id" => {
                    self.ids.insert(attribute.value.to_string(), index);
                }
                "fill" | "stroke" => paints.extend(ids_in(&attribute.value)),
                _ => references.extend(ids_in(&attribute.value)),
            }
        }
        self.nodes.push(Node {
            kind: Kind::of(element.local_name().as_ref()),
            children: Vec::new(),
            references,
            paints,
        });
        match self.open.last() {
            Some(&parent) => self.nodes[parent].children.push(index),
            None => self.roots.push(index),
        }
        self.open.push(index);
    }

    pub fn close(&mut self) {
        self.open.pop();
    }

    pub fn amount(&self) -> u32 {
        self.roots.iter().map(|&root| self.of(root)).fold(0, plus)
    }

    fn of(&self, index: usize) -> u32 {
        let node = &self.nodes[index];
        let base = self.base(node);
        node.paints
            .iter()
            .filter_map(|id| self.ids.get(id))
            .map(|&target| times(self.of(target), base))
            .fold(base, plus)
    }

    fn base(&self, node: &Node) -> u32 {
        let children = node
            .children
            .iter()
            .filter(|&&child| self.nodes[child].kind == Kind::Plain)
            .map(|&child| self.of(child));
        let references = node
            .references
            .iter()
            .filter_map(|id| self.ids.get(id))
            .map(|&target| self.nodes[target].kind.weighed(self.of(target)));
        children.chain(references).fold(1, plus)
    }
}

fn ids_in(value: &str) -> impl Iterator<Item = String> + '_ {
    value.split('#').skip(1).filter_map(|after| {
        let id: String = after
            .chars()
            .take_while(|character| {
                !matches!(character, ')' | '"' | '\'' | ';' | ',') && !character.is_whitespace()
            })
            .collect();
        (!id.is_empty()).then_some(id)
    })
}

const CAP: u32 = limits::SVG_DRAWING + 1;

fn plus(left: u32, right: u32) -> u32 {
    left.saturating_add(right).min(CAP)
}

fn times(left: u32, right: u32) -> u32 {
    left.saturating_mul(right).min(CAP)
}
