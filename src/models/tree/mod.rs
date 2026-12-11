use std::collections::HashMap;

use ego_tree;
use lasso::{Rodeo, Spur};
use serde_json;

use crate::layouts::tree_dir_svg::LineLayout;

pub struct Tree {
    pub tree: ego_tree::Tree<Spur>,
    pub rodeo: Rodeo, // string interner
    pub node_properties: HashMap<Spur, Option<serde_json::Map<String, serde_json::Value>>>,
    pub max_level: u32,
    level_index: Vec<Vec<ego_tree::NodeId>>, // level => list of nodes
}

impl Tree {
    pub fn new() -> Self {
        let mut rodeo = Rodeo::default();
        let root_key = rodeo.get_or_intern("root");
        Tree {
            tree: ego_tree::Tree::new(root_key),
            node_properties: HashMap::new(),
            rodeo,
            level_index: vec![],
            max_level: 0,
        }
    }

    pub fn get_by_path_mut(
        &mut self,
        path_seq: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Option<ego_tree::NodeMut<'_, Spur>> {
        let mut parent = self.tree.root();
        for item in path_seq {
            parent = match &parent
                .children()
                .filter(|n| self.rodeo.resolve(n.value()) == item.as_ref())
                .next()
            {
                Some(node) => self.tree.get(node.id()).unwrap(),
                None => return None,
            }
        }
        Some(self.tree.get_mut(parent.id()).unwrap())
    }

    pub fn build_indexes(&mut self) {
        //build level index
        self.level_index.clear();
        self.level_index.push(vec![]);
        for node in self.tree.nodes() {
            let level: u32 = node.ancestors().count().try_into().unwrap(); //includes root
            if (level + 1) as usize > self.level_index.len() {
                self.level_index.push(vec![node.id()]);
            } else {
                self.level_index[level as usize].push(node.id());
            };
            self.max_level = std::cmp::max(self.max_level, level);
        }
    }

    pub fn bottom_up_iter_with_level(
        &self,
    ) -> impl std::iter::Iterator<Item = (u32, &ego_tree::NodeId)> {
        let mut it = Box::new(
            self.level_index[self.max_level as usize]
                .iter()
                .map(|n| (self.max_level, n)),
        ) as Box<dyn std::iter::Iterator<Item = (u32, &ego_tree::NodeId)>>;
        for i in (0..self.max_level).rev() {
            it = Box::new(it.chain(self.level_index[i as usize].iter().map(move |n| (i, n))));
        }
        it
    }

    pub fn top_down_iter_with_level(
        &self,
    ) -> impl std::iter::Iterator<Item = (u32, &ego_tree::NodeId)> {
        let mut it = Box::new(self.level_index[0].iter().map(|n| (0u32, n)))
            as Box<dyn std::iter::Iterator<Item = (u32, &ego_tree::NodeId)>>;
        for i in 1..self.max_level + 1 {
            it = Box::new(it.chain(self.level_index[i as usize].iter().map(move |n| (i, n))));
        }
        it
    }
}

///Tree node trait that will be passed to templates
///provides any data templates may use

pub struct TemplateNode<'a> {
    pub node: ego_tree::NodeRef<'a, Spur>,
    pub rodeo: &'a Rodeo,
}

impl<'a> TemplateNode<'a> {
    pub fn new(node: ego_tree::NodeRef<'a, Spur>, rodeo: &'a Rodeo) -> Self {
        Self { node, rodeo }
    }

    pub fn name(&self) -> &str {
        self.rodeo.resolve(self.node.value())
    }

    pub fn id(&self) -> String {
        //annoyingly, NodeId index is private. But it implements Debug, so..
        let formatted = format!("{:?}", self.node.id());
        let value = &formatted[7..formatted.len() - 1];
        format!("node_{}", value)
    }
}

pub struct TemplateLine<'a> {
    pub line: &'a LineLayout,
}

impl<'a> TemplateLine<'a> {
    pub fn new(line: &'a LineLayout) -> Self {
        Self { line }
    }
}
