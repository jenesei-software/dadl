use crate::capabilities::FilterOperator;
use crate::record::DataValue;
use uuid::Uuid;

/// Comparison operators for typed field filters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparisonOperator {
    Eq,
    Ne,
    Lt,
    Lte,
    Gt,
    Gte,
}

impl ComparisonOperator {
    pub(crate) fn filter_operator(self) -> FilterOperator {
        match self {
            Self::Eq => FilterOperator::Eq,
            Self::Ne => FilterOperator::Ne,
            Self::Lt => FilterOperator::Lt,
            Self::Lte => FilterOperator::Lte,
            Self::Gt => FilterOperator::Gt,
            Self::Gte => FilterOperator::Gte,
        }
    }

    pub(crate) fn is_ordering(self) -> bool {
        !matches!(self, Self::Eq | Self::Ne)
    }
}

/// Typed logical filter tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    Compare {
        field: String,
        operator: ComparisonOperator,
        value: DataValue,
    },
    In {
        field: String,
        values: Vec<DataValue>,
    },
    IsNull {
        field: String,
        is_null: bool,
    },
    And(Vec<Filter>),
    Or(Vec<Filter>),
    Not(Box<Filter>),
}

/// Sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Sort instruction on a stored field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sort {
    pub field: String,
    pub direction: SortDirection,
}

impl Sort {
    pub fn asc(field: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            direction: SortDirection::Asc,
        }
    }

    pub fn desc(field: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            direction: SortDirection::Desc,
        }
    }
}

/// Limit/offset page request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageRequest {
    pub limit: u32,
    pub offset: u32,
}

impl PageRequest {
    pub const MAX_LIMIT: u32 = 1000;

    pub fn new(limit: u32, offset: u32) -> Self {
        Self { limit, offset }
    }
}

/// Record-level access condition evaluated by storage during a query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryPolicy {
    pub expression: String,
    pub actor_id: Option<Uuid>,
    pub actor_role: Option<String>,
}

/// Typed logical query over stored and computed fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    pub filter: Option<Filter>,
    pub sort: Vec<Sort>,
    pub page: PageRequest,
    pub policy: Option<QueryPolicy>,
    /// Optional stored-field projection; `None` returns all stored fields.
    pub projection: Option<Vec<String>>,
}

impl Query {
    pub fn new(page: PageRequest) -> Self {
        Self {
            filter: None,
            sort: Vec::new(),
            page,
            policy: None,
            projection: None,
        }
    }

    pub fn with_filter(mut self, filter: Filter) -> Self {
        self.filter = Some(filter);
        self
    }

    pub fn with_sort(mut self, sort: Vec<Sort>) -> Self {
        self.sort = sort;
        self
    }

    pub fn with_policy(mut self, policy: QueryPolicy) -> Self {
        self.policy = Some(policy);
        self
    }

    pub fn with_projection(mut self, projection: Vec<String>) -> Self {
        self.projection = Some(projection);
        self
    }
}

/// Deterministic page of results.
#[derive(Debug, Clone, PartialEq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub total: usize,
    pub limit: u32,
    pub offset: u32,
}
