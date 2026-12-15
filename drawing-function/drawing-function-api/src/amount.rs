use quick_xml::events::BytesStart;

const DEFINING: [&str; 7] = [
    "defs",
    "clipPath",
    "mask",
    "pattern",
    "filter",
    "linearGradient",
    "radialGradient",
];

struct Node {
    defining: bool,
    children: Vec<usize>,
}

#[derive(Default)]
pub struct Tree {
    nodes: Vec<Node>,
    roots: Vec<usize>,
    open: Vec<usize>,
}

impl Tree {
    pub fn open(&mut self, element: &BytesStart) {
        let index = self.nodes.len();
        self.nodes.push(Node {
            defining: DEFINING.contains(&element.local_name().as_ref()),
            children: Vec::new(),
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
        self.roots.iter().map(|&root| self.of(root)).sum()
    }

    fn of(&self, index: usize) -> u32 {
        let node = &self.nodes[index];
        1 + node
            .children
            .iter()
            .filter(|&&child| !self.nodes[child].defining)
            .map(|&child| self.of(child))
            .sum::<u32>()
    }
}
