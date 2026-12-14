use crate::parallel::{Bdd, Node, NodeId, SuccessorTasks, TaskId, Variable};
use crossbeam_queue::SegQueue;
use dashmap::DashMap;
use std::cmp::min;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

struct ExpandTerminationDetection {
    is_done: AtomicBool,
    idle_workers: AtomicUsize,
    sleep_lock: Mutex<()>,
    cvar: Condvar,
}

impl Bdd {
    pub(crate) fn expand(
        &mut self,
        a_id: NodeId,
        b_id: NodeId,
        total_workers: usize,
    ) -> DashMap<Variable, DashMap<TaskId, SuccessorTasks>> {
        let terminate = Arc::new(ExpandTerminationDetection {
            is_done: AtomicBool::new(false),
            idle_workers: AtomicUsize::new(0),
            sleep_lock: Mutex::new(()),
            cvar: Condvar::new(),
        });
        let expand_tasks = SegQueue::new();
        expand_tasks.push(TaskId(a_id, b_id));
        let reduction_tasks: DashMap<Variable, DashMap<TaskId, SuccessorTasks>> = DashMap::new();
        reduction_tasks.insert(Variable::TERMINAL_VARIABLE, DashMap::new());

        thread::scope(|s| {
            for _ in 0..total_workers {
                s.spawn(|| {
                    let terminate = terminate.clone();
                    loop {
                        if terminate.is_done.load(Ordering::Acquire) {
                            break;
                        }

                        if let Some((a_id, b_id)) =
                            expand_tasks.pop().map(|task_id| (task_id.0, task_id.1))
                        {
                            let task_id = TaskId(a_id, b_id);
                            if a_id.is_terminal() && b_id.is_terminal() {
                                reduction_tasks
                                    .get(&Variable::TERMINAL_VARIABLE)
                                    .expect("A Queue for terminals should be present")
                                    .insert(
                                        task_id,
                                        SuccessorTasks(TaskId(a_id, b_id), TaskId(a_id, b_id)),
                                    );
                                continue;
                            }

                            let a = self.nodes.get(&a_id).unwrap(); // TODO Add a function to retrieve nodes and avoid direct `nodes` access
                            let b = self.nodes.get(&b_id).unwrap();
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

                            let low_task_id = TaskId(low_a, low_b);
                            let high_task_id = TaskId(high_a, high_b);

                            let successor_tasks = SuccessorTasks::new(low_task_id, high_task_id);

                            let inserted = if let Some(task_queue) = reduction_tasks.get(&v) {
                                task_queue.insert(task_id, successor_tasks).is_none()
                            } else {
                                reduction_tasks
                                    .entry(v)
                                    .or_default()
                                    .insert(task_id, successor_tasks)
                                    .is_none()
                            };

                            if !inserted {
                                continue;
                            }

                            expand_tasks.push(TaskId(low_a, low_b));
                            expand_tasks.push(TaskId(high_a, high_b));
                            terminate.cvar.notify_one();

                            continue;
                        }

                        let idle_workers =
                            terminate.idle_workers.fetch_add(1, Ordering::SeqCst) + 1;
                        if idle_workers == total_workers {
                            terminate.is_done.store(true, Ordering::Release);
                            terminate.cvar.notify_all();
                            break;
                        }
                        let mut guard = terminate.sleep_lock.lock().unwrap();
                        while !terminate.is_done.load(Ordering::Acquire) && expand_tasks.is_empty()
                        {
                            let (new_guard, result) = terminate
                                .cvar
                                .wait_timeout(guard, Duration::from_millis(10))
                                .unwrap();

                            guard = new_guard;

                            if result.timed_out() {
                                break;
                            }
                        }
                        drop(guard);
                        terminate.idle_workers.fetch_sub(1, Ordering::SeqCst);
                    }
                });
            }
        });

        reduction_tasks
    }

    pub(crate) fn reduce(
        &mut self,
        tasks: SegQueue<(Variable, SegQueue<(TaskId, SuccessorTasks)>)>,
        root_nodes: (NodeId, NodeId),
        total_workers: usize,
    ) -> NodeId {
        let results = DashMap::new();
        while let Some((variable, tasks_level)) = tasks.pop() {
            thread::scope(|s| {
                for _ in 0..total_workers {
                    s.spawn(|| {
                        while let Some((task_id, successor_tasks)) = tasks_level.pop() {
                            let (a_id, b_id) = (task_id.0, task_id.1);
                            if a_id.is_terminal() && b_id.is_terminal() {
                                if a_id.is_one() && b_id.is_one() {
                                    results.insert(task_id, NodeId::TERMINAL_1);
                                } else {
                                    results.insert(task_id, NodeId::TERMINAL_0);
                                }
                                continue;
                            }

                            let (low_task_id, high_task_id) = successor_tasks.into();

                            let h = results
                                .get(&high_task_id)
                                .map(|r| *r.value())
                                .unwrap_or_else(|| {
                                    panic!("Task {task_id} high_result {high_task_id} not found")
                                });
                            let l = results
                                .get(&low_task_id)
                                .map(|r| *r.value())
                                .unwrap_or_else(|| {
                                    panic!("Task {task_id} low_result {low_task_id} not found")
                                });

                            let c_node_id = if l != h {
                                self.ensure_node(variable, l, h)
                            } else {
                                l
                            };

                            results.insert(task_id, c_node_id);
                        }
                    });
                }
            });
        }

        results
            .remove(&TaskId(root_nodes.0, root_nodes.1))
            .unwrap()
            .1
    }

    pub(crate) fn transform_tasks(
        tasks: DashMap<Variable, DashMap<TaskId, SuccessorTasks>>,
    ) -> SegQueue<(Variable, SegQueue<(TaskId, SuccessorTasks)>)> {
        let mut variables = BTreeSet::new();
        tasks.iter().for_each(|item| {
            variables.insert(*item.key());
        });

        let transformed_tasks: SegQueue<(Variable, SegQueue<(TaskId, SuccessorTasks)>)> =
            SegQueue::new();
        for var in variables.into_iter().rev() {
            let task_queue = SegQueue::new();
            let (_, tasks) = tasks.remove(&var).unwrap();
            for (task_id, successor_results) in tasks {
                task_queue.push((task_id, successor_results));
            }
            transformed_tasks.push((var, task_queue));
        }
        transformed_tasks
    }

    pub fn apply(&mut self, total_workers: usize, a_id: NodeId, b_id: NodeId) -> (NodeId, Node) {
        let tasks = self.expand(a_id, b_id, total_workers);

        // transform the no longer needed map into a queue
        let transformed_tasks = Self::transform_tasks(tasks);

        let root_id = self.reduce(transformed_tasks, (a_id, b_id), total_workers);
        let root_node = self.nodes.get(&root_id).map(|r| *r.value()).unwrap();

        (root_id, root_node)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parallel::graph::tests::make_thesis_example_bdds;
    use crate::test_utils::parallel::helpers::generated_tasks_into_set;

    #[test]
    fn basic_apply_invariants() {
        // Taken from Ruddy:
        // https://github.com/sybila/ruddy/blob/e9b014b7fe3f5b1e8929632dc8a5ca4f9cde717e/src/split/apply.rs#L424
        let mut bdd = Bdd::new();
        let total_workers = 2;

        let a_id = bdd.ensure_node(Variable(1), NodeId::TERMINAL_0, NodeId::TERMINAL_1);
        let b_id = bdd.ensure_node(Variable(2), NodeId::TERMINAL_0, NodeId::TERMINAL_1);
        let (tt_id, _) = (NodeId::TERMINAL_1, Node::one());
        let (ff_id, ff) = (NodeId::TERMINAL_0, Node::zero());

        let (res_id, _) = bdd.apply(total_workers, a_id, a_id);
        assert_eq!(res_id, a_id);

        let (res_id, _) = bdd.apply(total_workers, a_id, tt_id);
        assert_eq!(res_id, a_id);

        let (res_id, res) = bdd.apply(total_workers, a_id, ff_id);
        assert_eq!(res_id, ff_id);
        assert_eq!(res, ff);

        let (res_id, res) = bdd.apply(total_workers, a_id, b_id);
        let (res2_id, res2) = bdd.apply(total_workers, b_id, a_id);
        assert_eq!(res_id, res2_id);
        assert_eq!(res2, res);
    }

    #[test]
    fn generating_tasks_thesis_example() {
        let (mut bdd, a_id, b_id) = make_thesis_example_bdds();

        let task_set = generated_tasks_into_set(bdd.expand(a_id, b_id, 5));
        let expected_results = BTreeSet::from([
            (NodeId::TERMINAL_0, NodeId::TERMINAL_0),
            (NodeId::TERMINAL_0, NodeId::TERMINAL_1),
            (NodeId::TERMINAL_0, NodeId::from(2)),
            (NodeId::TERMINAL_0, NodeId::from(2)),
            (NodeId::TERMINAL_1, NodeId::TERMINAL_0),
            (NodeId::TERMINAL_1, NodeId::TERMINAL_1),
            (NodeId::TERMINAL_1, NodeId::from(2)),
            (NodeId::TERMINAL_1, NodeId::from(2)),
            (NodeId::from(2), NodeId::from(6)),
            (NodeId::from(2), NodeId::from(6)),
            (NodeId::from(3), NodeId::from(7)),
            (NodeId::from(3), NodeId::from(7)),
            (NodeId::from(4), NodeId::from(7)),
            (NodeId::from(4), NodeId::from(7)),
            (NodeId::from(5), NodeId::from(7)),
        ]);
        assert_eq!(expected_results, task_set);
    }

    #[test]
    fn assert_thesis_example_apply() {
        let (mut bdd, a_root_id, b_root_id) = make_thesis_example_bdds();
        assert_eq!(8, bdd.nodes.len());

        let total_workers = 3;
        let (_, c1) = bdd.apply(total_workers, a_root_id, b_root_id);
        assert_eq!(c1.variable, Variable(1));
        assert_eq!(c1.low_child, NodeId::TERMINAL_0);

        let c2 = bdd.nodes.get(&c1.high_child).unwrap();
        assert_eq!(c2.variable, Variable(2));
        assert_eq!(c2.high_child, NodeId::TERMINAL_0);

        let c3 = bdd.nodes.get(&c2.low_child).unwrap();
        assert_eq!(c3.variable, Variable(3));
        assert_eq!(c3.low_child, NodeId::TERMINAL_0);
        assert_eq!(c3.high_child, NodeId::TERMINAL_1);

        assert_eq!(bdd.nodes.len(), 10);
    }

    #[test]
    fn merge_then_apply_matches_single_bdd_apply() {
        let (mut bdd_ab, a_root_id, b_root_id) = make_thesis_example_bdds();
        let total_workers = 3;
        let (_, expected) = bdd_ab.apply(total_workers, a_root_id, b_root_id);

        let mut bdd_a = Bdd::new();
        let a4_id = bdd_a.ensure_node(Variable(3), NodeId::TERMINAL_0, NodeId::TERMINAL_1);
        let a3_id = bdd_a.ensure_node(Variable(2), NodeId::TERMINAL_1, a4_id);
        let a2_id = bdd_a.ensure_node(Variable(2), NodeId::TERMINAL_0, a4_id);
        let a1_id = bdd_a.ensure_node(Variable(1), a2_id, a3_id);

        let bdd_b = Bdd::new();
        let b3_id = bdd_b.ensure_node(Variable(3), NodeId::TERMINAL_1, NodeId::TERMINAL_0);
        let b2_id = bdd_b.ensure_node(Variable(3), NodeId::TERMINAL_0, NodeId::TERMINAL_1);
        let b1_id = bdd_b.ensure_node(Variable(2), b2_id, b3_id);

        let id_map = bdd_a.merge(&bdd_b);
        let (_, actual) = bdd_a.apply(total_workers, a1_id, id_map[&b1_id]);

        // Assertions
        assert_eq!(actual.variable, expected.variable);
        assert_eq!(actual.low_child, NodeId::TERMINAL_0);
        assert_eq!(actual.low_child, expected.low_child);

        let expected = *bdd_ab.nodes.get(&expected.high_child).unwrap().value();
        let actual = *bdd_a.nodes.get(&actual.high_child).unwrap().value();
        assert_eq!(actual.variable, expected.variable);
        assert_eq!(actual.high_child, NodeId::TERMINAL_0);
        assert_eq!(actual.high_child, expected.high_child);

        let expected = *bdd_ab.nodes.get(&expected.low_child).unwrap().value();
        let actual = *bdd_a.nodes.get(&actual.low_child).unwrap().value();
        assert_eq!(actual.variable, expected.variable);
        assert_eq!(actual.high_child, NodeId::TERMINAL_1);
        assert_eq!(actual.high_child, expected.high_child);
        assert_eq!(actual.low_child, NodeId::TERMINAL_0);
        assert_eq!(actual.low_child, expected.low_child);
    }
}
