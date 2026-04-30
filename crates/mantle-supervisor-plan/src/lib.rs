#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupervisorNodeKind {
    Root,
    LexicalChild,
    RuntimeConfiguredChild,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestartStrategy {
    OneForOne,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeKind {
    Supervises,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupervisorNode {
    pub id: NodeId,
    pub name: String,
    pub kind: SupervisorNodeKind,
    pub process: String,
    pub permanent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupervisorEdge {
    pub from: NodeId,
    pub to: NodeId,
    pub kind: EdgeKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupervisorPlan {
    pub strategy: RestartStrategy,
    pub nodes: Vec<SupervisorNode>,
    pub edges: Vec<SupervisorEdge>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanValidationError {
    MissingRoot,
    MultipleRoots,
    DuplicateNode(NodeId),
    UnknownNode(NodeId),
    SelfLoop(NodeId),
    NodeWithoutIncomingEdge(NodeId),
    Cycle,
}

impl SupervisorPlan {
    pub fn validate(&self) -> Result<(), PlanValidationError> {
        let mut known_nodes = BTreeSet::new();
        let mut roots = 0usize;

        for node in &self.nodes {
            if !known_nodes.insert(node.id) {
                return Err(PlanValidationError::DuplicateNode(node.id));
            }
            if matches!(node.kind, SupervisorNodeKind::Root) {
                roots += 1;
            }
        }

        match roots {
            0 => return Err(PlanValidationError::MissingRoot),
            1 => {}
            _ => return Err(PlanValidationError::MultipleRoots),
        }

        let mut incoming_edges: BTreeMap<NodeId, usize> = BTreeMap::new();
        let mut adjacency: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();

        for edge in &self.edges {
            if edge.from == edge.to {
                return Err(PlanValidationError::SelfLoop(edge.from));
            }
            if !known_nodes.contains(&edge.from) {
                return Err(PlanValidationError::UnknownNode(edge.from));
            }
            if !known_nodes.contains(&edge.to) {
                return Err(PlanValidationError::UnknownNode(edge.to));
            }

            *incoming_edges.entry(edge.to).or_insert(0) += 1;
            adjacency.entry(edge.from).or_default().push(edge.to);
        }

        for node in &self.nodes {
            if !matches!(node.kind, SupervisorNodeKind::Root)
                && incoming_edges.get(&node.id).copied().unwrap_or(0) == 0
            {
                return Err(PlanValidationError::NodeWithoutIncomingEdge(node.id));
            }
        }

        let mut indegree: BTreeMap<NodeId, usize> = self
            .nodes
            .iter()
            .map(|node| (node.id, incoming_edges.get(&node.id).copied().unwrap_or(0)))
            .collect();
        let mut queue: VecDeque<NodeId> = indegree
            .iter()
            .filter_map(|(node_id, degree)| (*degree == 0).then_some(*node_id))
            .collect();
        let mut visited = 0usize;

        while let Some(node_id) = queue.pop_front() {
            visited += 1;
            if let Some(children) = adjacency.get(&node_id) {
                for child in children {
                    if let Some(degree) = indegree.get_mut(child) {
                        *degree -= 1;
                        if *degree == 0 {
                            queue.push_back(*child);
                        }
                    }
                }
            }
        }

        if visited != self.nodes.len() {
            return Err(PlanValidationError::Cycle);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        EdgeKind, NodeId, PlanValidationError, RestartStrategy, SupervisorEdge, SupervisorNode,
        SupervisorNodeKind, SupervisorPlan,
    };

    #[test]
    fn validates_a_simple_root_to_child_graph() {
        let plan = SupervisorPlan {
            strategy: RestartStrategy::OneForOne,
            nodes: vec![
                SupervisorNode {
                    id: NodeId(1),
                    name: "root".to_string(),
                    kind: SupervisorNodeKind::Root,
                    process: "RootProc".to_string(),
                    permanent: true,
                },
                SupervisorNode {
                    id: NodeId(2),
                    name: "worker".to_string(),
                    kind: SupervisorNodeKind::RuntimeConfiguredChild,
                    process: "Worker".to_string(),
                    permanent: true,
                },
            ],
            edges: vec![SupervisorEdge {
                from: NodeId(1),
                to: NodeId(2),
                kind: EdgeKind::Supervises,
            }],
        };

        assert_eq!(plan.validate(), Ok(()));
    }

    #[test]
    fn rejects_cycles() {
        let plan = SupervisorPlan {
            strategy: RestartStrategy::OneForOne,
            nodes: vec![
                SupervisorNode {
                    id: NodeId(1),
                    name: "root".to_string(),
                    kind: SupervisorNodeKind::Root,
                    process: "RootProc".to_string(),
                    permanent: true,
                },
                SupervisorNode {
                    id: NodeId(2),
                    name: "worker".to_string(),
                    kind: SupervisorNodeKind::RuntimeConfiguredChild,
                    process: "Worker".to_string(),
                    permanent: true,
                },
            ],
            edges: vec![
                SupervisorEdge {
                    from: NodeId(1),
                    to: NodeId(2),
                    kind: EdgeKind::Supervises,
                },
                SupervisorEdge {
                    from: NodeId(2),
                    to: NodeId(1),
                    kind: EdgeKind::Supervises,
                },
            ],
        };

        assert_eq!(plan.validate(), Err(PlanValidationError::Cycle));
    }

    #[test]
    fn rejects_duplicate_node_ids() {
        let plan = SupervisorPlan {
            strategy: RestartStrategy::OneForOne,
            nodes: vec![
                SupervisorNode {
                    id: NodeId(1),
                    name: "root".to_string(),
                    kind: SupervisorNodeKind::Root,
                    process: "RootProc".to_string(),
                    permanent: true,
                },
                SupervisorNode {
                    id: NodeId(1),
                    name: "worker".to_string(),
                    kind: SupervisorNodeKind::RuntimeConfiguredChild,
                    process: "Worker".to_string(),
                    permanent: true,
                },
            ],
            edges: Vec::new(),
        };

        assert_eq!(
            plan.validate(),
            Err(PlanValidationError::DuplicateNode(NodeId(1)))
        );
    }
}
