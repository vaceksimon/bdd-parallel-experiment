use crate::sequential::{Bdd, Node, NodeId, TaskVisitor, Variable};
use std::cmp::min;

impl Bdd {
    pub fn apply_recursive(&mut self, a_id: NodeId, b_id: NodeId) -> (NodeId, Node) {
        self.apply_recursive_with(a_id, b_id, &mut ())
    }

    pub fn apply_recursive_with<V: TaskVisitor>(
        &mut self,
        a_id: NodeId,
        b_id: NodeId,
        visitor: &mut V,
    ) -> (NodeId, Node) {
        visitor.visit(a_id, b_id);
        if a_id.is_terminal() && b_id.is_terminal() {
            return if a_id.is_one() && b_id.is_one() {
                (
                    NodeId::TERMINAL_1,
                    self.nodes[NodeId::TERMINAL_1.as_usize()],
                )
            } else {
                (
                    NodeId::TERMINAL_0,
                    self.nodes[NodeId::TERMINAL_0.as_usize()],
                )
            };
        }

        if let Some(found_node_id) = self.task_cache.get(&(a_id, b_id)) {
            return (*found_node_id, self.nodes[found_node_id.as_usize()]);
        }

        let a = self.nodes[a_id.as_usize()];
        let b = self.nodes[b_id.as_usize()];
        let v = min(a.variable, b.variable);

        let (low_a, high_a) = if a.variable == v {
            (a.low_child, a.high_child)
        } else {
            (a_id, a_id)
        };

        let (low_b, high_b) = if b.variable == v {
            (b.low_child, b.high_child)
        } else {
            (b_id, b_id)
        };

        let l = self.apply_recursive_with(low_a, low_b, visitor);
        let h = self.apply_recursive_with(high_a, high_b, visitor);

        let (c_node_id, c) = if l != h {
            self.ensure_node(v, l.0, h.0)
        } else {
            l
        };

        self.task_cache.insert((a_id, b_id), c_node_id);
        (c_node_id, c)
    }

    pub fn apply_iterative(&mut self, a_id: NodeId, b_id: NodeId) -> (NodeId, Node) {
        self.apply_iterative_with(a_id, b_id, &mut ())
    }

    pub fn apply_iterative_with<V: TaskVisitor>(
        &mut self,
        a_id: NodeId,
        b_id: NodeId,
        visitor: &mut V,
    ) -> (NodeId, Node) {
        // stack contains tasks that need to be done
        let mut stack: Vec<(NodeId, NodeId, Variable)> =
            vec![(a_id, b_id, Variable::UNDEFINED_VARIABLE)];
        // results contains results of tasks
        let mut results: Vec<(NodeId, Node)> = vec![];

        while let Some((a_id, b_id, variable)) = stack.pop() {
            visitor.visit(a_id, b_id);
            if a_id.is_terminal() && b_id.is_terminal() {
                if a_id.is_one() && b_id.is_one() {
                    results.push((
                        NodeId::TERMINAL_1,
                        self.nodes[NodeId::TERMINAL_1.as_usize()],
                    ));
                } else {
                    results.push((
                        NodeId::TERMINAL_0,
                        self.nodes[NodeId::TERMINAL_0.as_usize()],
                    ));
                };
                continue;
            }

            if variable.is_undefined() {
                if let Some(found_node_id) = self.task_cache.get(&(a_id, b_id)) {
                    results.push((*found_node_id, self.nodes[found_node_id.as_usize()]));
                    continue;
                }

                let a = self.nodes[a_id.as_usize()];
                let b = self.nodes[b_id.as_usize()];
                let v = min(a.variable, b.variable);

                let (low_a, high_a) = if a.variable == v {
                    (a.low_child, a.high_child)
                } else {
                    (a_id, a_id)
                };

                let (low_b, high_b) = if b.variable == v {
                    (b.low_child, b.high_child)
                } else {
                    (b_id, b_id)
                };

                stack.push((a_id, b_id, v));
                stack.push((high_a, high_b, Variable::UNDEFINED_VARIABLE));
                stack.push((low_a, low_b, Variable::UNDEFINED_VARIABLE));

                continue;
            }

            let h = results.pop().expect("low result present in result stack");
            let l = results.pop().expect("high result present in result stack");

            let (c_node_id, c) = if l != h {
                self.ensure_node(variable, l.0, h.0)
            } else {
                l
            };

            self.task_cache.insert((a_id, b_id), c_node_id);
            results.push((c_node_id, c));
        }

        let (root_id, root) = results.pop().expect("only one result expected");
        assert!(results.is_empty());
        (root_id, root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sequential::TaskTracker;
    use crate::sequential::graph::tests::make_thesis_example_bdds;

    type ApplyFn = fn(&mut Bdd, NodeId, NodeId) -> (NodeId, Node);

    fn basic_apply_invariants(apply: ApplyFn) {
        // Taken from Ruddy:
        // https://github.com/sybila/ruddy/blob/e9b014b7fe3f5b1e8929632dc8a5ca4f9cde717e/src/split/apply.rs#L424
        let mut bdd = Bdd::new();

        let (a_id, a) = bdd.ensure_node(Variable(1), NodeId::TERMINAL_0, NodeId::TERMINAL_1);
        let (b_id, _) = bdd.ensure_node(Variable(2), NodeId::TERMINAL_0, NodeId::TERMINAL_1);
        let (tt_id, _) = (NodeId::TERMINAL_1, Node::one());
        let (ff_id, ff) = (NodeId::TERMINAL_0, Node::zero());

        let (res_id, res) = apply(&mut bdd, a_id, a_id);
        assert_eq!(res_id, a_id);
        assert_eq!(res, a);

        let (res_id, res) = apply(&mut bdd, a_id, tt_id);
        assert_eq!(res_id, a_id);
        assert_eq!(res, a);

        let (res_id, res) = apply(&mut bdd, a_id, ff_id);
        assert_eq!(res_id, ff_id);
        assert_eq!(res, ff);

        let (res_id, res) = apply(&mut bdd, a_id, b_id);
        let (res2_id, res2) = apply(&mut bdd, b_id, a_id);
        assert_eq!(res_id, res2_id);
        assert_eq!(res2, res);
    }

    #[test]
    fn basic_apply_recursive_invariants() {
        basic_apply_invariants(Bdd::apply_recursive);
    }

    #[test]
    fn basic_apply_iterative_invariants() {
        basic_apply_invariants(Bdd::apply_iterative);
    }

    fn assert_thesis_example_apply(apply: ApplyFn) {
        let (mut bdd, a_root_id, b_root_id) = make_thesis_example_bdds();

        let (_, c1) = apply(&mut bdd, a_root_id, b_root_id);
        assert_eq!(c1.variable, Variable(1));
        assert_eq!(c1.low_child.as_usize(), 0);

        let c2 = bdd.nodes[c1.high_child.as_usize()];
        assert_eq!(c2.variable, Variable(2));
        assert_eq!(c2.high_child.as_usize(), 0);

        let c3 = bdd.nodes[c2.low_child.as_usize()];
        assert_eq!(c3.variable, Variable(3));
        assert_eq!(c3.low_child.as_usize(), 0);
        assert_eq!(c3.high_child.as_usize(), 1);

        assert_eq!(bdd.nodes.len(), 10);
    }

    #[test]
    fn apply_recursion_thesis_example() {
        assert_thesis_example_apply(Bdd::apply_recursive);
    }

    #[test]
    fn apply_iterative_thesis_example() {
        assert_thesis_example_apply(Bdd::apply_iterative);
    }

    #[test]
    fn merge_then_apply_matches_single_bdd_apply() {
        let (mut bdd_ab, a_root_id, b_root_id) = make_thesis_example_bdds();
        let (_, expected) = bdd_ab.apply_recursive(a_root_id, b_root_id);

        let mut bdd_a = Bdd::new();
        let (a4_id, _) = bdd_a.ensure_node(Variable(3), NodeId::TERMINAL_0, NodeId::TERMINAL_1);
        let (a3_id, _) = bdd_a.ensure_node(Variable(2), NodeId::TERMINAL_1, a4_id);
        let (a2_id, _) = bdd_a.ensure_node(Variable(2), NodeId::TERMINAL_0, a4_id);
        let (a1_id, _) = bdd_a.ensure_node(Variable(1), a2_id, a3_id);

        let mut bdd_b = Bdd::new();
        let (b3_id, _) = bdd_b.ensure_node(Variable(3), NodeId::TERMINAL_1, NodeId::TERMINAL_0);
        let (b2_id, _) = bdd_b.ensure_node(Variable(3), NodeId::TERMINAL_0, NodeId::TERMINAL_1);
        let (b1_id, _) = bdd_b.ensure_node(Variable(2), b2_id, b3_id);

        let id_map = bdd_a.merge(&bdd_b);
        let (_, actual) = bdd_a.apply_recursive(a1_id, id_map[&b1_id]);

        assert_eq!(actual, expected);
    }

    #[test]
    fn visitor_test() {
        let (mut bdd, a_id, b_id) = make_thesis_example_bdds();
        let mut visited_recursive: TaskTracker = TaskTracker::new();
        bdd.apply_recursive_with(a_id, b_id, &mut visited_recursive);

        let (mut bdd, a_id, b_id) = make_thesis_example_bdds();
        let mut visited_iter: TaskTracker = TaskTracker::new();
        bdd.apply_iterative_with(a_id, b_id, &mut visited_iter);

        assert_eq!(visited_recursive, visited_iter);
    }
}
