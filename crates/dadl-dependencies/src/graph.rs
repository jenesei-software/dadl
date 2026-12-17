use crate::error::DependencyError;
use dadl_expressions::CompiledExpression;
use std::collections::{BTreeMap, BTreeSet};

/// Deterministic dependency graph over compiled DADL expressions.
#[derive(Debug, Clone)]
pub struct DependencyGraph {
    pub(crate) nodes: BTreeMap<String, CompiledExpression>,
    pub(crate) dependencies: BTreeMap<String, BTreeSet<String>>,
    pub(crate) dependents: BTreeMap<String, BTreeSet<String>>,
    pub(crate) external_inputs: BTreeSet<String>,
    pub(crate) external_dependents: BTreeMap<String, BTreeSet<String>>,
    pub(crate) order: Vec<String>,
}

impl DependencyGraph {
    /// Build a deterministic dependency graph from named compiled expressions.
    pub fn build<I>(definitions: I) -> Result<Self, DependencyError>
    where
        I: IntoIterator<Item = (String, CompiledExpression)>,
    {
        let mut nodes = BTreeMap::new();
        for (name, expression) in definitions {
            if nodes.contains_key(&name) {
                return Err(DependencyError::DuplicateNode { node: name });
            }
            nodes.insert(name, expression);
        }

        let node_names: BTreeSet<String> = nodes.keys().cloned().collect();
        let mut dependencies = BTreeMap::new();
        let mut dependents: BTreeMap<String, BTreeSet<String>> = node_names
            .iter()
            .map(|name| (name.clone(), BTreeSet::new()))
            .collect();
        let mut external_inputs = BTreeSet::new();
        let mut external_dependents: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

        for (name, expression) in &nodes {
            let mut node_dependencies = BTreeSet::new();
            for reference in expression.references() {
                if node_names.contains(reference) {
                    node_dependencies.insert(reference.clone());
                    dependents
                        .entry(reference.clone())
                        .or_default()
                        .insert(name.clone());
                } else {
                    external_inputs.insert(reference.clone());
                    external_dependents
                        .entry(reference.clone())
                        .or_default()
                        .insert(name.clone());
                }
            }
            dependencies.insert(name.clone(), node_dependencies);
        }

        let order = topological_order(&nodes, &dependencies, &dependents)?;
        Ok(Self {
            nodes,
            dependencies,
            dependents,
            external_inputs,
            external_dependents,
            order,
        })
    }

    /// Return the internal dependencies of a node.
    pub fn dependencies(&self, node: &str) -> Option<&BTreeSet<String>> {
        self.dependencies.get(node)
    }

    /// Return the nodes that depend on a node.
    pub fn dependents(&self, node: &str) -> Option<&BTreeSet<String>> {
        self.dependents.get(node)
    }

    /// Return all external input paths referenced by nodes.
    pub fn external_inputs(&self) -> &BTreeSet<String> {
        &self.external_inputs
    }

    /// Return the deterministic topological evaluation order.
    pub fn evaluation_order(&self) -> &[String] {
        &self.order
    }

    /// Return true when a node with this name exists.
    pub fn contains_node(&self, node: &str) -> bool {
        self.nodes.contains_key(node)
    }

    /// Compute affected nodes in topological order for changed external inputs.
    pub fn affected_nodes(
        &self,
        changed_inputs: &[String],
    ) -> Result<Vec<String>, DependencyError> {
        if changed_inputs.is_empty() {
            return Ok(Vec::new());
        }
        let mut dirty = BTreeSet::new();
        for input in changed_inputs {
            let mut matched = false;
            for (external, direct_nodes) in &self.external_dependents {
                let is_match = external == input
                    || external
                        .strip_prefix(input)
                        .is_some_and(|rest| rest.starts_with('.'));
                if is_match {
                    matched = true;
                    dirty.extend(direct_nodes.iter().cloned());
                }
            }
            if !matched {
                return Err(DependencyError::UnknownInput {
                    input: input.clone(),
                });
            }
        }

        let mut queue: Vec<String> = dirty.iter().cloned().collect();
        while let Some(node) = queue.pop() {
            if let Some(dependents) = self.dependents.get(&node) {
                for dependent in dependents {
                    if dirty.insert(dependent.clone()) {
                        queue.push(dependent.clone());
                    }
                }
            }
        }

        Ok(self
            .order
            .iter()
            .filter(|node| dirty.contains(*node))
            .cloned()
            .collect())
    }
}

fn topological_order(
    nodes: &BTreeMap<String, CompiledExpression>,
    dependencies: &BTreeMap<String, BTreeSet<String>>,
    dependents: &BTreeMap<String, BTreeSet<String>>,
) -> Result<Vec<String>, DependencyError> {
    let mut remaining_dependencies: BTreeMap<String, usize> = dependencies
        .iter()
        .map(|(node, deps)| (node.clone(), deps.len()))
        .collect();
    let mut ready: BTreeSet<String> = remaining_dependencies
        .iter()
        .filter(|(_, count)| **count == 0)
        .map(|(node, _)| node.clone())
        .collect();
    let mut order = Vec::with_capacity(nodes.len());

    while let Some(node) = ready.iter().next().cloned() {
        ready.remove(&node);
        order.push(node.clone());
        if let Some(dependents) = dependents.get(&node) {
            for dependent in dependents {
                if let Some(count) = remaining_dependencies.get_mut(dependent) {
                    *count -= 1;
                    if *count == 0 {
                        ready.insert(dependent.clone());
                    }
                }
            }
        }
    }

    if order.len() != nodes.len() {
        let cycle = find_cycle(nodes, dependencies);
        return Err(DependencyError::Cycle { cycle });
    }
    Ok(order)
}

fn find_cycle(
    nodes: &BTreeMap<String, CompiledExpression>,
    dependencies: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<String> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Color {
        White,
        Gray,
        Black,
    }
    fn visit(
        node: &str,
        dependencies: &BTreeMap<String, BTreeSet<String>>,
        colors: &mut BTreeMap<String, Color>,
        stack: &mut Vec<String>,
        result: &mut Option<Vec<String>>,
    ) -> bool {
        colors.insert(node.to_string(), Color::Gray);
        stack.push(node.to_string());
        if let Some(deps) = dependencies.get(node) {
            for dependency in deps {
                match colors.get(dependency).copied().unwrap_or(Color::White) {
                    Color::White => {
                        if visit(dependency, dependencies, colors, stack, result) {
                            return true;
                        }
                    }
                    Color::Gray => {
                        let start = stack
                            .iter()
                            .position(|entry| entry == dependency)
                            .unwrap_or(0);
                        let mut cycle = stack[start..].to_vec();
                        cycle.push(dependency.clone());
                        *result = Some(cycle);
                        return true;
                    }
                    Color::Black => {}
                }
            }
        }
        stack.pop();
        colors.insert(node.to_string(), Color::Black);
        false
    }

    let mut colors: BTreeMap<String, Color> = nodes
        .keys()
        .map(|name| (name.clone(), Color::White))
        .collect();
    let mut stack = Vec::new();
    let mut result = None;
    for node in nodes.keys() {
        if colors.get(node).copied() == Some(Color::White)
            && visit(node, dependencies, &mut colors, &mut stack, &mut result)
        {
            break;
        }
    }
    result.unwrap_or_default()
}
