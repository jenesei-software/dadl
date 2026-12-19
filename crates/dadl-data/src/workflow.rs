use crate::record::RecordId;
use uuid::Uuid;

/// Input for appending one workflow transition audit entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewWorkflowAuditEntry {
    pub entity: String,
    pub record_id: RecordId,
    pub from_state: String,
    pub to_state: String,
    pub actor_id: Option<Uuid>,
    pub actor_role: Option<String>,
}

/// Persisted workflow transition audit entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowAuditEntry {
    pub id: i64,
    pub entity: String,
    pub record_id: RecordId,
    pub from_state: String,
    pub to_state: String,
    pub actor_id: Option<Uuid>,
    pub actor_role: Option<String>,
    pub occurred_at: String,
}
