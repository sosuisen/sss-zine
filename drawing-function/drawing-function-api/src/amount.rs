use std::collections::HashMap;

use quick_xml::XmlVersion;
use quick_xml::events::BytesStart;

use crate::image::image_amounts;
use crate::limits;
use crate::svg::SvgProblem;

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
    images: u32,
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
        let mut images = 0;
        for attribute in element.attributes().flatten() {
            let value = attribute
                .normalized_value(XmlVersion::default())
                .unwrap_or_else(|_| attribute.value.clone());
            images = image_amounts(&value).fold(images, plus);
            match attribute.key.as_ref() {
                "id" => {
                    self.ids.insert(value.into_owned(), index);
                }
                "fill" | "stroke" => paints.extend(ids_in(&value)),
                "style" => {
                    for declaration in value.split(';') {
                        let name = declaration.split(':').next().unwrap_or_default().trim();
                        if matches!(name, "fill" | "stroke") {
                            paints.extend(ids_in(declaration));
                        } else {
                            references.extend(ids_in(declaration));
                        }
                    }
                }
                _ => references.extend(ids_in(&value)),
            }
        }
        self.nodes.push(Node {
            kind: Kind::of(element.local_name().as_ref()),
            children: Vec::new(),
            references,
            paints,
            images,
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

    pub fn amount(&self) -> Result<u32, SvgProblem> {
        self.counted_amount()
            .filter(|amount| *amount <= limits::SVG_DRAWING)
            .ok_or(SvgProblem::TooMuchToDraw)
    }

    fn counted_amount(&self) -> Option<u32> {
        let mut states = vec![State::New; self.nodes.len()];
        let mut counts = vec![Counted::default(); self.nodes.len()];
        let mut total = 0;
        for &root in &self.roots {
            self.count(root, &mut states, &mut counts)?;
            total = plus(total, counts[root].amount);
        }
        Some(total)
    }

    fn count(&self, start: usize, states: &mut [State], counts: &mut [Counted]) -> Option<()> {
        let mut stack = vec![Frame::new(start, self.dependencies(start))];
        states[start] = State::Busy;
        while let Some(frame) = stack.last_mut() {
            match frame.next() {
                Some(dependency) => match states[dependency] {
                    State::Done => {}
                    State::Busy => return None,
                    State::New => {
                        states[dependency] = State::Busy;
                        stack.push(Frame::new(dependency, self.dependencies(dependency)));
                    }
                },
                None => {
                    let index = frame.index;
                    stack.pop();
                    counts[index] = self.counted(index, counts);
                    if counts[index].references > REFERENCE_DEPTH {
                        return None;
                    }
                    states[index] = State::Done;
                }
            }
        }
        Some(())
    }

    fn targets<'a>(&'a self, ids: &'a [String]) -> impl Iterator<Item = usize> + 'a {
        ids.iter().filter_map(|id| self.ids.get(id).copied())
    }

    fn drawn_children(&self, node: &Node) -> impl Iterator<Item = usize> {
        node.children
            .iter()
            .copied()
            .filter(|&child| self.nodes[child].kind == Kind::Plain)
    }

    fn dependencies(&self, index: usize) -> Vec<usize> {
        let node = &self.nodes[index];
        self.drawn_children(node)
            .chain(self.targets(&node.references))
            .chain(self.targets(&node.paints))
            .collect()
    }

    fn counted(&self, index: usize, counts: &[Counted]) -> Counted {
        let amount_of = |index: usize| counts[index].amount;
        let node = &self.nodes[index];
        let children = self.drawn_children(node).map(amount_of);
        let references = self
            .targets(&node.references)
            .map(|target| self.nodes[target].kind.weighed(amount_of(target)));
        let base = children.chain(references).fold(plus(1, node.images), plus);
        let amount = self
            .targets(&node.paints)
            .map(|target| times(amount_of(target), base))
            .fold(base, plus);
        let references = self
            .drawn_children(node)
            .map(|child| counts[child].references)
            .chain(
                self.targets(&node.references)
                    .chain(self.targets(&node.paints))
                    .map(|target| counts[target].references + 1),
            )
            .max()
            .unwrap_or(0);
        Counted { amount, references }
    }
}

fn ids_in(value: &str) -> impl Iterator<Item = String> + '_ {
    value.match_indices('#').flat_map(|(at, _)| {
        let rest = &value[at + 1..];
        let short: String = rest
            .chars()
            .take_while(|character| {
                !matches!(character, ')' | '"' | '\'' | ';' | ',' | '#')
                    && !character.is_whitespace()
            })
            .collect();
        let long = rest.split(')').next().unwrap_or_default();
        let long = (long != short).then(|| long.to_owned());
        [Some(short), long]
            .into_iter()
            .flatten()
            .filter(|id| !id.is_empty())
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    New,
    Busy,
    Done,
}

#[derive(Clone, Copy, Default)]
struct Counted {
    amount: u32,
    references: usize,
}

struct Frame {
    index: usize,
    dependencies: std::vec::IntoIter<usize>,
}

impl Frame {
    fn new(index: usize, dependencies: Vec<usize>) -> Self {
        Self {
            index,
            dependencies: dependencies.into_iter(),
        }
    }

    fn next(&mut self) -> Option<usize> {
        self.dependencies.next()
    }
}

const REFERENCE_DEPTH: usize = 100;

const CAP: u32 = limits::SVG_DRAWING + 1;

fn plus(left: u32, right: u32) -> u32 {
    left.saturating_add(right).min(CAP)
}

fn times(left: u32, right: u32) -> u32 {
    left.saturating_mul(right).min(CAP)
}
