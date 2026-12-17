use crate::error::DependencyError;
use crate::graph::DependencyGraph;
use crate::state::{ComputationState, RecomputeReport, build_context, insert_path};
use dadl_expressions::{EvaluationContext, ExprValue};
use std::collections::{BTreeMap, BTreeSet};

impl DependencyGraph {
    /// Evaluate every node in topological order over the base context.
    pub fn compute_all(
        &self,
        base: &EvaluationContext,
    ) -> Result<ComputationState, DependencyError> {
        let mut computed = BTreeMap::new();
        let mut context = base.clone();
        for node in &self.order {
            let value = self.nodes[node].evaluate(&context).map_err(|error| {
                DependencyError::Evaluation {
                    node: node.clone(),
                    error,
                }
            })?;
            insert_path(&mut context, node, value.clone());
            computed.insert(node.clone(), value);
        }
        Ok(ComputationState {
            base: base.clone(),
            computed,
        })
    }

    /// Incrementally apply external input updates and recompute affected nodes only.
    pub fn recompute(
        &self,
        state: &mut ComputationState,
        updates: &[(String, ExprValue)],
    ) -> Result<RecomputeReport, DependencyError> {
        let changed_inputs: Vec<String> = updates.iter().map(|(path, _)| path.clone()).collect();
        let affected = self.affected_nodes(&changed_inputs)?;
        let affected_set: BTreeSet<String> = affected.iter().cloned().collect();

        let mut new_base = state.base.clone();
        for (path, value) in updates {
            insert_path(&mut new_base, path, value.clone());
        }

        let mut new_values = state.computed.clone();
        let mut context = build_context(&new_base, &new_values);
        for node in &affected {
            let value = self.nodes[node].evaluate(&context).map_err(|error| {
                DependencyError::Evaluation {
                    node: node.clone(),
                    error,
                }
            })?;
            insert_path(&mut context, node, value.clone());
            new_values.insert(node.clone(), value);
        }

        let skipped: Vec<String> = self
            .order
            .iter()
            .filter(|node| !affected_set.contains(*node))
            .cloned()
            .collect();

        state.base = new_base;
        state.computed = new_values;
        Ok(RecomputeReport {
            recomputed: affected,
            skipped,
        })
    }
}
