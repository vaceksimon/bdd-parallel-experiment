use crossbeam_queue::SegQueue;
use dashmap::DashMap;
use uuid::Uuid;

pub mod apply;
pub mod common;
#[cfg(test)]
mod comparison_tests;
pub mod graph;

#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd, Debug)]
pub struct NodeId(pub(crate) Uuid);
#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd, Debug)]
pub struct Variable(pub(crate) u32);

#[derive(Clone, Copy, Eq, Hash, Ord, PartialOrd, PartialEq, Debug)]
pub struct Node {
    pub(crate) variable: Variable,
    pub(crate) low_child: NodeId,
    pub(crate) high_child: NodeId,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq, Debug)]
pub struct TaskId(pub(crate) NodeId, pub(crate) NodeId);
#[derive(Debug)]
pub struct SuccessorTasks(TaskId, TaskId);

#[derive(Clone, Debug)]
pub struct Bdd {
    pub(crate) nodes: DashMap<NodeId, Node>,
    pub(crate) node_table: DashMap<Node, NodeId>,
}

pub(crate) type GeneratedReductionTasks = DashMap<Variable, DashMap<TaskId, SuccessorTasks>>;
pub(crate) type ReductionTasks = SegQueue<(Variable, SegQueue<(TaskId, SuccessorTasks)>)>;
