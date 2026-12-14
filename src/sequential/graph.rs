use crate::sequential::{Bdd, Node, NodeId, Variable};
use std::collections::HashMap;

impl Bdd {
    pub fn new() -> Self {
        let terminal_0 = Node::zero();
        let terminal_1 = Node::one();

        Bdd {
            nodes: Vec::from([terminal_0, terminal_1]),
            node_table: HashMap::new(),
            task_cache: HashMap::new(),
        }
    }

    pub(crate) fn ensure_node(
        &mut self,
        variable: Variable,
        low_child: NodeId,
        high_child: NodeId,
    ) -> (NodeId, Node) {
        let needle = Node::new(variable, low_child, high_child);
        if let Some(found) = self.node_table.get(&needle) {
            (*found, needle)
        } else {
            let node_id = NodeId(self.nodes.len());
            self.nodes.push(needle);
            self.node_table.insert(needle, node_id);
            (node_id, needle)
        }
    }

    /// Merge all nodes from `other` into this BDD's storage.
    ///
    /// Child links are rebuilt using this BDD's node IDs. Uniqueness is preserved
    /// through the internal node table, so structurally identical nodes are shared.
    ///
    /// Returns a mapping from node IDs in `other` to their corresponding IDs here.
    pub fn merge(&mut self, other: &Bdd) -> HashMap<NodeId, NodeId> {
        let mut id_map = HashMap::new();
        id_map.insert(NodeId::TERMINAL_0, NodeId::TERMINAL_0);
        id_map.insert(NodeId::TERMINAL_1, NodeId::TERMINAL_1);

        for i in 2..other.nodes.len() {
            Self::merge_node(self, other, NodeId(i), &mut id_map);
        }

        id_map
    }

    fn merge_node(
        &mut self,
        other: &Bdd,
        id: NodeId,
        id_map: &mut HashMap<NodeId, NodeId>,
    ) -> NodeId {
        if let Some(&mapped) = id_map.get(&id) {
            return mapped;
        }

        let node = other.nodes[id.as_usize()];
        let low = Self::merge_node(self, other, node.low_child, id_map);
        let high = Self::merge_node(self, other, node.high_child, id_map);
        let (new_id, _) = self.ensure_node(node.variable, low, high);
        id_map.insert(id, new_id);
        new_id
    }

    /// Extract the subgraph reachable from `root` into a new BDD.
    ///
    /// Node IDs are recomputed for the extracted BDD. Returns the new BDD together
    /// with the remapped ID of `root`.
    pub fn extract(&self, root: NodeId) -> (Bdd, NodeId) {
        let mut extracted = Bdd::new();
        let mut id_map = HashMap::new();
        id_map.insert(NodeId::TERMINAL_0, NodeId::TERMINAL_0);
        id_map.insert(NodeId::TERMINAL_1, NodeId::TERMINAL_1);

        let new_root = Self::extract_node(&mut extracted, self, root, &mut id_map);
        (extracted, new_root)
    }

    fn extract_node(
        extracted: &mut Bdd,
        source: &Bdd,
        id: NodeId,
        id_map: &mut HashMap<NodeId, NodeId>,
    ) -> NodeId {
        if let Some(&mapped) = id_map.get(&id) {
            return mapped;
        }

        let node = source.nodes[id.as_usize()];
        let low = Self::extract_node(extracted, source, node.low_child, id_map);
        let high = Self::extract_node(extracted, source, node.high_child, id_map);
        let (new_id, _) = extracted.ensure_node(node.variable, low, high);
        id_map.insert(id, new_id);
        new_id
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn make_thesis_example_bdds() -> (Bdd, NodeId, NodeId) {
        // Two BDDs taken from Lukas Urban's Thesis
        // https://is.muni.cz/th/danz1/Thesis.pdf#page=20
        let mut bdd = Bdd::new();

        let (a4_id, _) = bdd.ensure_node(Variable(3), NodeId::TERMINAL_0, NodeId::TERMINAL_1);
        let (a3_id, _) = bdd.ensure_node(Variable(2), NodeId::TERMINAL_1, a4_id);
        let (a2_id, _) = bdd.ensure_node(Variable(2), NodeId::TERMINAL_0, a4_id);
        let (a1_id, _) = bdd.ensure_node(Variable(1), a2_id, a3_id);

        let (b3_id, _) = bdd.ensure_node(Variable(3), NodeId::TERMINAL_1, NodeId::TERMINAL_0);
        let (b2_id, _) = bdd.ensure_node(Variable(3), NodeId::TERMINAL_0, NodeId::TERMINAL_1);
        let (b1_id, _) = bdd.ensure_node(Variable(2), b2_id, b3_id);

        (bdd, a1_id, b1_id)
    }

    #[test]
    fn thesis_example_constructs_correctly() {
        let (bdd, a_root_id, b_root_id) = make_thesis_example_bdds();

        let a1 = bdd.nodes[a_root_id.as_usize()];
        assert_eq!(a1.variable, Variable(1));

        let a2 = bdd.nodes[a1.low_child.as_usize()];
        assert_eq!(a2.variable, Variable(2));
        assert!(a2.low_child.is_zero());

        let a3 = bdd.nodes[a1.high_child.as_usize()];
        assert_eq!(a3.variable, a2.variable);
        assert!(a3.low_child.is_one());

        assert_eq!(a2.high_child, a3.high_child);
        let a4_id = a3.high_child;
        let a4 = bdd.nodes[a4_id.as_usize()];
        assert_eq!(a4.variable, Variable(3));
        assert_eq!(a4.low_child, a2.low_child);
        assert_eq!(a4.high_child, a3.low_child);

        let b1 = bdd.nodes[b_root_id.as_usize()];
        assert_eq!(b1.variable, Variable(2));

        let b2_id = b1.low_child;
        let b2 = bdd.nodes[b2_id.as_usize()];
        assert_eq!(a4_id, b2_id);
        assert_eq!(a4, b2);

        let b3 = bdd.nodes[b1.high_child.as_usize()];
        assert_eq!(b3.variable, Variable(3));
        assert!(b3.low_child.is_one());
        assert!(b3.high_child.is_zero());

        assert_eq!(bdd.nodes.len(), 8);
    }

    #[test]
    fn merge_remaps_ids_and_deduplicates_nodes() {
        let mut bdd_a = Bdd::new();
        let (a4_id, _) = bdd_a.ensure_node(Variable(3), NodeId::TERMINAL_0, NodeId::TERMINAL_1);
        let (a3_id, _) = bdd_a.ensure_node(Variable(2), NodeId::TERMINAL_1, a4_id);
        let (a2_id, _) = bdd_a.ensure_node(Variable(2), NodeId::TERMINAL_0, a4_id);
        bdd_a.ensure_node(Variable(1), a2_id, a3_id);

        let mut bdd_b = Bdd::new();
        let (b3_id, _) = bdd_b.ensure_node(Variable(3), NodeId::TERMINAL_1, NodeId::TERMINAL_0);
        let (b2_id, _) = bdd_b.ensure_node(Variable(3), NodeId::TERMINAL_0, NodeId::TERMINAL_1);
        let (b1_id, _) = bdd_b.ensure_node(Variable(2), b2_id, b3_id);

        let nodes_before = bdd_a.nodes.len();
        let id_map = bdd_a.merge(&bdd_b);

        assert_eq!(id_map[&NodeId::TERMINAL_0], NodeId::TERMINAL_0);
        assert_eq!(id_map[&NodeId::TERMINAL_1], NodeId::TERMINAL_1);
        assert_eq!(id_map[&b2_id], a4_id);

        let merged_b1_id = id_map[&b1_id];
        let merged_b1 = bdd_a.nodes[merged_b1_id.as_usize()];
        assert_eq!(merged_b1.variable, Variable(2));
        assert_eq!(merged_b1.low_child, a4_id);
        assert_eq!(merged_b1.high_child, id_map[&b3_id]);

        let merged_b3 = bdd_a.nodes[id_map[&b3_id].as_usize()];
        assert_eq!(merged_b3.variable, Variable(3));
        assert!(merged_b3.low_child.is_one());
        assert!(merged_b3.high_child.is_zero());

        assert_eq!(bdd_a.nodes.len(), nodes_before + 2);
    }

    #[test]
    fn extract_remaps_ids_and_preserves_structure() {
        let (bdd, a_root_id, b_root_id) = make_thesis_example_bdds();

        let (extracted, new_a_root_id) = bdd.extract(a_root_id);

        assert_eq!(extracted.nodes.len(), 6);

        let a1 = extracted.nodes[new_a_root_id.as_usize()];
        assert_eq!(a1.variable, Variable(1));

        let a2 = extracted.nodes[a1.low_child.as_usize()];
        assert_eq!(a2.variable, Variable(2));
        assert!(a2.low_child.is_zero());

        let a3 = extracted.nodes[a1.high_child.as_usize()];
        assert_eq!(a3.variable, Variable(2));
        assert!(a3.low_child.is_one());

        assert_eq!(a2.high_child, a3.high_child);
        let a4 = extracted.nodes[a2.high_child.as_usize()];
        assert_eq!(a4.variable, Variable(3));
        assert_eq!(a4.low_child, a2.low_child);
        assert_eq!(a4.high_child, a3.low_child);

        let (extracted_b, new_b_root_id) = bdd.extract(b_root_id);
        assert_eq!(extracted_b.nodes.len(), 5);

        let b1 = extracted_b.nodes[new_b_root_id.as_usize()];
        assert_eq!(b1.variable, Variable(2));

        let b2 = extracted_b.nodes[b1.low_child.as_usize()];
        assert_eq!(b2, a4);

        let b3 = extracted_b.nodes[b1.high_child.as_usize()];
        assert_eq!(b3.variable, Variable(3));
        assert!(b3.low_child.is_one());
        assert!(b3.high_child.is_zero());
    }

    #[test]
    fn extract_terminal_returns_terminals_only() {
        let bdd = Bdd::new();
        let (extracted, root) = bdd.extract(NodeId::TERMINAL_1);

        assert_eq!(root, NodeId::TERMINAL_1);
        assert_eq!(extracted.nodes.len(), 2);
    }
}
