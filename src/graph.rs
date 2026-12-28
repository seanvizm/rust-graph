use crate::models::Edge;
use std::collections::{HashSet, VecDeque};
use uuid::Uuid;

const MAX_VISITED_NODES: usize = 1_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TraversalDirection {
    Outgoing,
    Incoming,
    Both,
}

impl TraversalDirection {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "outgoing" => Some(Self::Outgoing),
            "incoming" => Some(Self::Incoming),
            "both" => Some(Self::Both),
            _ => None,
        }
    }
}

pub(crate) struct PathFrontier {
    pub(crate) node_id: Uuid,
    path: Vec<(Uuid, Edge)>,
}

pub(crate) struct BoundedPathSearch {
    target_id: Uuid,
    max_depth: usize,
    direction: TraversalDirection,
    relationship_type: Option<String>,
    visited: HashSet<Uuid>,
    frontier: VecDeque<PathFrontier>,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum PathSearchError {
    VisitedNodeLimit,
}

impl BoundedPathSearch {
    pub(crate) fn new(
        source_id: Uuid,
        target_id: Uuid,
        max_depth: usize,
        direction: TraversalDirection,
        relationship_type: Option<String>,
    ) -> Self {
        Self {
            target_id,
            max_depth,
            direction,
            relationship_type,
            visited: HashSet::from([source_id]),
            frontier: VecDeque::from([PathFrontier {
                node_id: source_id,
                path: Vec::new(),
            }]),
        }
    }

    pub(crate) fn next_frontier(&mut self) -> Option<PathFrontier> {
        while let Some(frontier) = self.frontier.pop_front() {
            if frontier.path.len() < self.max_depth {
                return Some(frontier);
            }
        }
        None
    }

    pub(crate) fn expand(
        &mut self,
        frontier: PathFrontier,
        candidates: Vec<Edge>,
    ) -> Result<Option<Vec<(Uuid, Edge)>>, PathSearchError> {
        let mut seen_edges = HashSet::new();
        for edge in candidates {
            if self
                .relationship_type
                .as_ref()
                .is_some_and(|kind| kind != &edge.relationship_type)
            {
                continue;
            }

            let edge_key = (edge.from_id, edge.to_id, edge.relationship_type.clone());
            if !seen_edges.insert(edge_key) {
                continue;
            }

            let next_id = match self.direction {
                TraversalDirection::Outgoing if edge.from_id == frontier.node_id => edge.to_id,
                TraversalDirection::Incoming if edge.to_id == frontier.node_id => edge.from_id,
                TraversalDirection::Both if edge.from_id == frontier.node_id => edge.to_id,
                TraversalDirection::Both if edge.to_id == frontier.node_id => edge.from_id,
                _ => continue,
            };

            if !self.visited.insert(next_id) {
                continue;
            }

            let mut next_path = frontier.path.clone();
            next_path.push((next_id, edge));
            if next_id == self.target_id {
                return Ok(Some(next_path));
            }

            if self.visited.len() >= MAX_VISITED_NODES {
                return Err(PathSearchError::VisitedNodeLimit);
            }

            self.frontier.push_back(PathFrontier {
                node_id: next_id,
                path: next_path,
            });
        }

        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use time::OffsetDateTime;

    fn edge(from_id: Uuid, to_id: Uuid, relationship_type: &str) -> Edge {
        Edge {
            from_id,
            to_id,
            relationship_type: relationship_type.to_string(),
            properties: HashMap::new(),
            created_at: OffsetDateTime::UNIX_EPOCH,
            updated_at: OffsetDateTime::UNIX_EPOCH,
        }
    }

    fn run_search(
        source_id: Uuid,
        target_id: Uuid,
        max_depth: usize,
        direction: TraversalDirection,
        relationship_type: Option<&str>,
        edges: &[Edge],
    ) -> Result<Option<Vec<(Uuid, Edge)>>, PathSearchError> {
        let mut search = BoundedPathSearch::new(
            source_id,
            target_id,
            max_depth,
            direction,
            relationship_type.map(str::to_owned),
        );

        while let Some(frontier) = search.next_frontier() {
            let candidates = edges
                .iter()
                .filter(|edge| match direction {
                    TraversalDirection::Outgoing => edge.from_id == frontier.node_id,
                    TraversalDirection::Incoming => edge.to_id == frontier.node_id,
                    TraversalDirection::Both => {
                        edge.from_id == frontier.node_id || edge.to_id == frontier.node_id
                    }
                })
                .cloned()
                .collect();
            if let Some(path) = search.expand(frontier, candidates)? {
                return Ok(Some(path));
            }
        }

        Ok(None)
    }

    #[test]
    fn finds_shortest_path_and_preserves_edge_order() {
        let source = Uuid::from_u128(1);
        let middle = Uuid::from_u128(2);
        let target = Uuid::from_u128(3);
        let direct = edge(source, target, "DIRECT");
        let edges = vec![edge(source, middle, "LINKS"), edge(middle, target, "LINKS"), direct.clone()];

        let path = run_search(source, target, 3, TraversalDirection::Outgoing, None, &edges)
            .unwrap()
            .unwrap();

        assert_eq!(path.len(), 1);
        assert_eq!(path[0].0, target);
        assert_eq!(path[0].1.relationship_type, direct.relationship_type);
    }

    #[test]
    fn respects_direction_and_relationship_filter() {
        let source = Uuid::from_u128(10);
        let target = Uuid::from_u128(11);
        let edges = vec![edge(target, source, "FOLLOWS"), edge(source, target, "BLOCKS")];

        assert!(run_search(
            source,
            target,
            1,
            TraversalDirection::Outgoing,
            Some("FOLLOWS"),
            &edges
        )
        .unwrap()
        .is_none());
        assert!(run_search(
            source,
            target,
            1,
            TraversalDirection::Incoming,
            Some("FOLLOWS"),
            &edges
        )
        .unwrap()
        .is_some());
        assert!(run_search(
            source,
            target,
            1,
            TraversalDirection::Both,
            Some("FOLLOWS"),
            &edges
        )
        .unwrap()
        .is_some());
        assert!(run_search(
            source,
            target,
            1,
            TraversalDirection::Outgoing,
            Some("BLOCKS"),
            &edges
        )
        .unwrap()
        .is_some());
    }

    #[test]
    fn does_not_traverse_beyond_max_depth() {
        let source = Uuid::from_u128(20);
        let middle = Uuid::from_u128(21);
        let target = Uuid::from_u128(22);
        let edges = vec![edge(source, middle, "LINKS"), edge(middle, target, "LINKS")];

        assert!(run_search(source, target, 1, TraversalDirection::Outgoing, None, &edges)
            .unwrap()
            .is_none());
        assert_eq!(
            run_search(source, target, 2, TraversalDirection::Outgoing, None, &edges)
                .unwrap()
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn stops_when_visited_node_limit_is_reached() {
        let source = Uuid::from_u128(30);
        let target = Uuid::from_u128(31);
        let edges = (1..MAX_VISITED_NODES)
            .map(|id| edge(source, Uuid::from_u128(100 + id as u128), "LINKS"))
            .collect::<Vec<_>>();

        assert!(matches!(
            run_search(
                source,
                target,
                2,
                TraversalDirection::Outgoing,
                None,
                &edges,
            ),
            Err(PathSearchError::VisitedNodeLimit)
        ));
    }

    #[test]
    fn parses_supported_directions_case_insensitively() {
        assert_eq!(TraversalDirection::parse("outgoing"), Some(TraversalDirection::Outgoing));
        assert_eq!(TraversalDirection::parse("INCOMING"), Some(TraversalDirection::Incoming));
        assert_eq!(TraversalDirection::parse("Both"), Some(TraversalDirection::Both));
        assert_eq!(TraversalDirection::parse("sideways"), None);
    }
}
