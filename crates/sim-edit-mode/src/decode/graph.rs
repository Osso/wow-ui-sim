//! Row boundaries that recover the most complete reading of a layout stream.

use super::{
    CacheReader, Grammar, SystemKind, candidate_reading, counted_name_span, header_spec_byte,
    optional_header_present, scan_system,
};
use crate::spec_bytes::LayoutRow;
#[cfg(test)]
use crate::work::record_parse_attempt;

#[derive(Clone, Copy)]
struct Continuation {
    rows: usize,
    clean: bool,
}

struct TokenNodes {
    cursors: Vec<usize>,
    by_cursor: Vec<u32>,
}

impl TokenNodes {
    fn new(bytes: &[u8]) -> Self {
        let mut cursors = vec![0];
        let mut by_cursor = vec![u32::MAX; bytes.len() + 1];
        by_cursor[0] = 0;
        let mut cursor = 0;
        while cursor < bytes.len() {
            while bytes.get(cursor).is_some_and(u8::is_ascii_whitespace) {
                cursor += 1;
            }
            if cursor >= bytes.len() {
                break;
            }
            while bytes
                .get(cursor)
                .is_some_and(|byte| !byte.is_ascii_whitespace())
            {
                cursor += 1;
            }
            let node = cursors.len();
            cursors.push(cursor);
            by_cursor[cursor] = node as u32;
        }
        Self { cursors, by_cursor }
    }

    fn len(&self) -> usize {
        self.cursors.len()
    }

    fn cursor(&self, node: usize) -> usize {
        self.cursors[node]
    }

    fn node_at(&self, cursor: usize) -> Option<usize> {
        let node = *self.by_cursor.get(cursor)?;
        (node != u32::MAX).then_some(node as usize)
    }
}

#[derive(Clone, Copy)]
struct RowEdge {
    after_header: usize,
    token1: i64,
    optional: bool,
    next: usize,
}

impl RowEdge {
    fn from_pending(pending: &PendingEdge, next: usize) -> Self {
        Self {
            after_header: pending.after_header,
            token1: pending.token1,
            optional: pending.optional,
            next,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct NodeEdges {
    optional: Option<RowEdge>,
    fallback: Option<RowEdge>,
    optional_header: bool,
}

#[derive(Clone, Copy, Default)]
struct PendingNode {
    optional: Option<PendingEdge>,
    fallback: Option<PendingEdge>,
    optional_header: bool,
}

#[derive(Clone, Copy)]
struct PendingEdge {
    after_header: usize,
    token1: i64,
    optional: bool,
    systems_start: usize,
    count: usize,
    kind: SystemKind,
}

struct SystemForest {
    next: Vec<Option<usize>>,
    continuation: Vec<bool>,
}

impl SystemForest {
    fn build(bytes: &[u8], tokens: &TokenNodes, kind: SystemKind) -> Self {
        let count = tokens.len();
        let mut next = vec![None; count];
        let mut continuation = vec![false; count];
        for node in 0..count {
            let mut reader = CacheReader {
                bytes,
                cursor: tokens.cursor(node),
            };
            if let Some(is_continuation) = scan_system(&mut reader, kind)
                && let Some(next_node) = tokens.node_at(reader.cursor)
            {
                next[node] = Some(next_node);
                continuation[node] = is_continuation;
            }
        }
        Self { next, continuation }
    }
}

struct PendingQuery {
    node: usize,
    optional: bool,
    edge: PendingEdge,
    forest_index: usize,
    start: usize,
    steps: usize,
}

struct EdgeResolver<'a> {
    kinds: &'a [SystemKind],
    forests: &'a [SystemForest],
    edges: Vec<NodeEdges>,
    queries: Vec<PendingQuery>,
}

impl<'a> EdgeResolver<'a> {
    fn new(size: usize, kinds: &'a [SystemKind], forests: &'a [SystemForest]) -> Self {
        Self {
            kinds,
            forests,
            edges: vec![NodeEdges::default(); size],
            queries: Vec::new(),
        }
    }

    fn push(&mut self, node: usize, optional: bool, pending: PendingEdge) {
        if pending.count == 0 {
            let edge = RowEdge::from_pending(&pending, pending.systems_start);
            self.set(node, optional, edge);
            return;
        }
        let Some(forest_index) = self.kinds.iter().position(|&kind| kind == pending.kind) else {
            return;
        };
        if self.forests[forest_index].continuation[pending.systems_start] {
            return;
        }
        self.queries.push(PendingQuery {
            node,
            optional,
            edge: pending,
            forest_index,
            start: pending.systems_start,
            steps: pending.count,
        });
    }

    fn set(&mut self, node: usize, optional: bool, edge: RowEdge) {
        if optional {
            self.edges[node].optional = Some(edge);
        } else {
            self.edges[node].fallback = Some(edge);
        }
    }

    fn finish(mut self) -> Vec<NodeEdges> {
        for forest_index in 0..self.forests.len() {
            let indices: Vec<usize> = (0..self.queries.len())
                .filter(|&index| self.queries[index].forest_index == forest_index)
                .collect();
            let queries: Vec<(usize, usize)> = indices
                .iter()
                .map(|&index| (self.queries[index].start, self.queries[index].steps))
                .collect();
            let answers = resolve_ancestors(&self.forests[forest_index].next, &queries);
            self.apply_answers(&indices, &answers);
        }
        self.edges
    }

    fn apply_answers(&mut self, indices: &[usize], answers: &[Option<usize>]) {
        for (position, answer) in answers.iter().enumerate() {
            let Some(next) = *answer else {
                continue;
            };
            let query = &self.queries[indices[position]];
            let node = query.node;
            let optional = query.optional;
            let edge = RowEdge::from_pending(&query.edge, next);
            self.set(node, optional, edge);
        }
    }
}

struct QueryTable<'a> {
    queries: &'a [(usize, usize)],
    head: Vec<u32>,
    next: Vec<u32>,
}

impl<'a> QueryTable<'a> {
    fn new(node_count: usize, queries: &'a [(usize, usize)]) -> Self {
        let mut head = vec![u32::MAX; node_count];
        let mut next = vec![u32::MAX; queries.len()];
        for (index, (node, _)) in queries.iter().enumerate() {
            next[index] = head[*node];
            head[*node] = index as u32;
        }
        Self {
            queries,
            head,
            next,
        }
    }

    fn answer(&self, node: usize, path: &[usize], results: &mut [Option<usize>]) {
        let depth = path.len() - 1;
        let mut index = self.head[node];
        while index != u32::MAX {
            let query = index as usize;
            let steps = self.queries[query].1;
            if steps <= depth {
                results[query] = Some(path[depth - steps]);
            }
            index = self.next[query];
        }
    }
}

#[derive(Clone, Copy)]
enum WalkStep {
    Enter(usize),
    Exit,
}

struct LayoutGraph {
    tokens: TokenNodes,
    edges: Vec<NodeEdges>,
}

impl LayoutGraph {
    fn build(bytes: &[u8], grammar: Grammar) -> Self {
        let tokens = TokenNodes::new(bytes);
        let pending = build_pending_nodes(bytes, grammar, &tokens);
        let kinds = pending_kinds(&pending);
        let forests: Vec<SystemForest> = kinds
            .iter()
            .map(|&kind| SystemForest::build(bytes, &tokens, kind))
            .collect();
        let edges = resolve_edges(pending, &kinds, &forests);
        Self { tokens, edges }
    }
}

fn build_pending_nodes(bytes: &[u8], grammar: Grammar, tokens: &TokenNodes) -> Vec<PendingNode> {
    (0..tokens.len())
        .map(|node| pending_node_edges(bytes, grammar, node, tokens))
        .collect()
}

fn pending_node_edges(
    bytes: &[u8],
    grammar: Grammar,
    node: usize,
    tokens: &TokenNodes,
) -> PendingNode {
    let mut reader = CacheReader {
        bytes,
        cursor: tokens.cursor(node),
    };
    let Some(token1) = reader.read_int() else {
        return PendingNode::default();
    };
    let after_header = reader.cursor;
    if !grammar.v2 {
        let fallback = pending_legacy_edge(bytes, after_header, token1, grammar, tokens);
        return PendingNode {
            fallback,
            ..PendingNode::default()
        };
    }
    pending_v2_node(bytes, grammar, after_header, token1, tokens)
}

fn pending_v2_node(
    bytes: &[u8],
    grammar: Grammar,
    after_header: usize,
    token1: i64,
    tokens: &TokenNodes,
) -> PendingNode {
    let mut probe = CacheReader {
        bytes,
        cursor: after_header,
    };
    let optional_header = optional_header_present(&mut probe, token1, grammar);
    let optional = optional_header
        .then(|| pending_v2_edge(bytes, after_header, token1, true, grammar, tokens))
        .flatten();
    let fallback = pending_v2_edge(bytes, after_header, token1, false, grammar, tokens);
    PendingNode {
        optional,
        fallback,
        optional_header,
    }
}

fn pending_v2_edge(
    bytes: &[u8],
    after_header: usize,
    token1: i64,
    optional: bool,
    grammar: Grammar,
    tokens: &TokenNodes,
) -> Option<PendingEdge> {
    let mut reader = CacheReader {
        bytes,
        cursor: after_header,
    };
    let (_spec_byte, effective) = header_spec_byte(&mut reader, token1, grammar, optional)?;
    reader.read_token()?;
    let count = reader.read_count()?;
    let systems_start = tokens.node_at(reader.cursor)?;
    Some(PendingEdge {
        after_header,
        token1,
        optional,
        systems_start,
        count,
        kind: SystemKind::from_layout(grammar, effective),
    })
}

fn pending_legacy_edge(
    bytes: &[u8],
    after_header: usize,
    token1: i64,
    grammar: Grammar,
    tokens: &TokenNodes,
) -> Option<PendingEdge> {
    if token1 < 0 {
        return None;
    }
    let mut reader = CacheReader {
        bytes,
        cursor: after_header,
    };
    counted_name_span(bytes, &mut reader.cursor, token1 as usize)?;
    reader.read_int()?;
    let count = reader.read_count()?;
    let systems_start = tokens.node_at(reader.cursor)?;
    Some(PendingEdge {
        after_header,
        token1,
        optional: false,
        systems_start,
        count,
        kind: SystemKind::from_layout(grammar, 0),
    })
}

fn pending_kinds(pending: &[PendingNode]) -> Vec<SystemKind> {
    let mut kinds = Vec::new();
    for node in pending {
        for edge in [node.optional, node.fallback].into_iter().flatten() {
            if !kinds.contains(&edge.kind) {
                kinds.push(edge.kind);
            }
        }
    }
    kinds
}

fn resolve_edges(
    pending: Vec<PendingNode>,
    kinds: &[SystemKind],
    forests: &[SystemForest],
) -> Vec<NodeEdges> {
    let mut resolver = EdgeResolver::new(pending.len(), kinds, forests);
    for (node, pending_node) in pending.into_iter().enumerate() {
        resolver.edges[node].optional_header = pending_node.optional_header;
        if let Some(edge) = pending_node.optional {
            resolver.push(node, true, edge);
        }
        if let Some(edge) = pending_node.fallback {
            resolver.push(node, false, edge);
        }
    }
    resolver.finish()
}

fn child_adjacency(next: &[Option<usize>]) -> (Vec<u32>, Vec<u32>) {
    let mut head = vec![u32::MAX; next.len()];
    let mut sibling = vec![u32::MAX; next.len()];
    for (node, parent) in next.iter().enumerate() {
        if let Some(parent) = parent {
            sibling[node] = head[*parent];
            head[*parent] = node as u32;
        }
    }
    (head, sibling)
}

fn resolve_ancestors(next: &[Option<usize>], queries: &[(usize, usize)]) -> Vec<Option<usize>> {
    let (head, sibling) = child_adjacency(next);
    let table = QueryTable::new(next.len(), queries);
    let mut results = vec![None; queries.len()];
    let mut path = Vec::new();
    let mut todo: Vec<WalkStep> = (0..next.len())
        .rev()
        .filter(|&node| next[node].is_none())
        .map(WalkStep::Enter)
        .collect();
    while let Some(step) = todo.pop() {
        match step {
            WalkStep::Exit => {
                path.pop();
            }
            WalkStep::Enter(node) => {
                path.push(node);
                table.answer(node, &path, &mut results);
                todo.push(WalkStep::Exit);
                let mut child = head[node];
                while child != u32::MAX {
                    todo.push(WalkStep::Enter(child as usize));
                    child = sibling[child as usize];
                }
            }
        }
    }
    results
}

pub(super) fn read_all_layouts(
    reader: &mut CacheReader<'_>,
    grammar: Grammar,
) -> (Vec<LayoutRow>, bool) {
    let graph = LayoutGraph::build(reader.bytes, grammar);
    let Some(start) = graph.tokens.node_at(reader.cursor) else {
        return (Vec::new(), has_tokens(reader.bytes, reader.cursor));
    };
    let mut recovery = Recovery::new(&graph);
    let plan = recovery.run(start);
    let rows = build_planned_rows(reader.bytes, grammar, &recovery, start);
    (rows, !plan.clean)
}

fn build_planned_rows(
    bytes: &[u8],
    grammar: Grammar,
    recovery: &Recovery<'_>,
    start: usize,
) -> Vec<LayoutRow> {
    let mut rows = Vec::new();
    let mut node = start;
    while let Some(edge) = recovery.choice(node) {
        node = edge.next;
        let row = candidate_reading(
            bytes,
            edge.after_header,
            edge.token1,
            grammar,
            edge.optional,
        )
        .expect("validated layout edge builds");
        rows.push(row);
    }
    rows
}

struct Recovery<'a> {
    graph: &'a LayoutGraph,
    scores: Vec<Option<Continuation>>,
    choices: Vec<Option<RowEdge>>,
    stack: Vec<RecoveryFrame>,
}

impl<'a> Recovery<'a> {
    fn new(graph: &'a LayoutGraph) -> Self {
        let count = graph.edges.len();
        Self {
            graph,
            scores: vec![None; count],
            choices: vec![None; count],
            stack: Vec::new(),
        }
    }

    fn choice(&self, node: usize) -> Option<RowEdge> {
        self.choices[node]
    }

    fn run(&mut self, start: usize) -> Continuation {
        if let Some(score) = self.scores[start] {
            return score;
        }
        let mut descend = Some(start);
        let mut returned = None;
        loop {
            if let Some(result) = self.step(&mut descend, &mut returned) {
                return result;
            }
        }
    }

    fn step(
        &mut self,
        descend: &mut Option<usize>,
        returned: &mut Option<Continuation>,
    ) -> Option<Continuation> {
        if let Some(node) = descend.take() {
            return self.descend(node, descend, returned);
        }
        let score = returned.take().expect("settled child continuation");
        let frame = self.stack.last_mut().expect("awaiting recovery frame");
        if let Some(next) = frame.absorb_child(score, &self.graph.edges) {
            *descend = Some(next);
            return None;
        }
        let finished = self.stack.pop().expect("completed recovery frame");
        self.finish(finished, returned)
    }

    fn descend(
        &mut self,
        node: usize,
        descend: &mut Option<usize>,
        returned: &mut Option<Continuation>,
    ) -> Option<Continuation> {
        if let Some(score) = self.scores[node] {
            *returned = Some(score);
            return None;
        }
        let (frame, child) = RecoveryFrame::open(node, &self.graph.edges);
        if let Some(next) = child {
            self.stack.push(frame);
            *descend = Some(next);
            return None;
        }
        self.finish(frame, returned)
    }

    fn finish(
        &mut self,
        frame: RecoveryFrame,
        returned: &mut Option<Continuation>,
    ) -> Option<Continuation> {
        self.scores[frame.node] = Some(frame.best_score);
        self.choices[frame.node] = frame.best_choice;
        if self.stack.is_empty() {
            Some(frame.best_score)
        } else {
            *returned = Some(frame.best_score);
            None
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum FrameMode {
    WaitingOptional,
    WaitingOnly,
    WaitingNonOptional,
    Done,
}

struct RecoveryFrame {
    node: usize,
    mode: FrameMode,
    pending: Option<RowEdge>,
    best_score: Continuation,
    best_choice: Option<RowEdge>,
}

impl RecoveryFrame {
    fn open(node: usize, edges: &[NodeEdges]) -> (Self, Option<usize>) {
        let node_edges = edges[node];
        if node_edges.optional_header {
            #[cfg(test)]
            record_parse_attempt();
        }
        if let Some(edge) = node_edges.optional {
            return Self::waiting(node, FrameMode::WaitingOptional, edge);
        }
        #[cfg(test)]
        record_parse_attempt();
        match node_edges.fallback {
            Some(edge) => Self::waiting(node, FrameMode::WaitingOnly, edge),
            None => (Self::leaf(node, edges.len() - 1), None),
        }
    }

    fn waiting(node: usize, mode: FrameMode, edge: RowEdge) -> (Self, Option<usize>) {
        let frame = Self {
            node,
            mode,
            pending: Some(edge),
            best_score: Continuation {
                rows: 0,
                clean: false,
            },
            best_choice: None,
        };
        (frame, Some(edge.next))
    }

    fn leaf(node: usize, end_node: usize) -> Self {
        Self {
            node,
            mode: FrameMode::Done,
            pending: None,
            best_score: Continuation {
                rows: 0,
                clean: node == end_node,
            },
            best_choice: None,
        }
    }

    fn absorb_child(&mut self, child: Continuation, edges: &[NodeEdges]) -> Option<usize> {
        let score = Continuation {
            rows: child.rows + 1,
            clean: child.clean,
        };
        match self.mode {
            FrameMode::WaitingOptional => self.absorb_optional(score, edges),
            FrameMode::WaitingNonOptional => {
                if continuation_better(score, self.best_score) {
                    self.best_score = score;
                    self.best_choice = self.pending.take();
                }
                self.mode = FrameMode::Done;
                None
            }
            FrameMode::WaitingOnly => {
                self.best_score = score;
                self.best_choice = self.pending.take();
                self.mode = FrameMode::Done;
                None
            }
            FrameMode::Done => None,
        }
    }

    fn absorb_optional(&mut self, score: Continuation, edges: &[NodeEdges]) -> Option<usize> {
        self.best_score = score;
        self.best_choice = self.pending.take();
        if score.clean {
            self.mode = FrameMode::Done;
            return None;
        }
        #[cfg(test)]
        record_parse_attempt();
        match edges[self.node].fallback {
            Some(edge) => {
                self.pending = Some(edge);
                self.mode = FrameMode::WaitingNonOptional;
                Some(edge.next)
            }
            None => {
                self.mode = FrameMode::Done;
                None
            }
        }
    }
}

fn continuation_better(candidate: Continuation, best: Continuation) -> bool {
    if candidate.clean != best.clean {
        return candidate.clean;
    }
    candidate.rows > best.rows
}

fn has_tokens(bytes: &[u8], cursor: usize) -> bool {
    bytes
        .get(cursor..)
        .is_some_and(|rest| rest.iter().any(|byte| !byte.is_ascii_whitespace()))
}
