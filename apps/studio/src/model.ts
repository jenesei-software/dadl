export type ModelFormat = "yaml" | "json";

export interface Diagnostic {
  severity: "error" | "warning";
  code: string;
  path: string;
  message: string;
}

export interface ToolError {
  code: string;
  message: string;
}

export interface FieldInspect {
  name: string;
  id: string;
  type: string;
  required: boolean;
  unique: boolean;
  computed?: string;
  target?: string;
  values?: string[];
  default?: string;
}

export interface EntityInspect {
  name: string;
  id: string;
  fields: FieldInspect[];
}

export interface PermissionsInspect {
  user_entity: string;
  role_field: string;
  role_name_field: string;
  policies: Record<string, Record<string, string[]>>;
}

export interface TransitionInspect {
  from: string;
  to: string;
  roles?: string[];
  set: Record<string, string>;
}

export interface WorkflowInspect {
  entity: string;
  field: string;
  initial: string;
  transitions: TransitionInspect[];
}

export interface NavigationInspect {
  label: string;
  view: string;
}

export interface ViewPageInspect {
  id: string;
  kind: string;
  entity: string;
  title: string;
  fields: string[];
  filters: string[];
  actions: string[];
}

export interface ViewsInspect {
  default: string;
  navigation: NavigationInspect[];
  pages: ViewPageInspect[];
}

export interface InspectReport {
  application_id: string;
  application_name: string;
  entity_count: number;
  field_count: number;
  computed_field_count: number;
  entities: EntityInspect[];
  permissions?: PermissionsInspect;
  workflows: WorkflowInspect[];
  views?: ViewsInspect;
}

export interface GraphNodeReport {
  field: string;
  expression: string;
  dependencies: string[];
  external_inputs: string[];
}

export interface EntityGraphReport {
  entity: string;
  evaluation_order: string[];
  nodes: GraphNodeReport[];
}

export interface GraphReport {
  entities: EntityGraphReport[];
}

export interface EvalReport {
  entity: string;
  expression: string;
  type: string;
  references: string[];
  value: unknown;
}

export interface TemplateInfo {
  name: string;
  description: string;
  source: string;
}

export interface TemplatesResponse {
  templates: TemplateInfo[];
}

export interface CheckResponse {
  valid: boolean;
  diagnostics: Diagnostic[];
  model: unknown;
  inspect: InspectReport | null;
}

export interface GraphResponse {
  valid: boolean;
  diagnostics: Diagnostic[];
  graph: GraphReport | null;
  error?: ToolError | null;
}

export interface EvalResponse {
  valid: boolean;
  diagnostics: Diagnostic[];
  result: EvalReport | null;
  error: ToolError | null;
}

export interface CompletionItem {
  label: string;
  kind: string;
  detail?: string;
  insert_text?: string;
}

export interface CompleteResponse {
  valid: boolean;
  diagnostics: Diagnostic[];
  completions: CompletionItem[];
}

export interface TraceStep {
  field: string;
  expression: string;
  dependencies: string[];
  external_inputs: string[];
  value?: unknown;
  error?: ToolError;
  line?: number;
}

export interface TraceReport {
  entity: string;
  steps: TraceStep[];
  values: Record<string, unknown>;
  error?: ToolError;
}

export interface TraceResponse {
  valid: boolean;
  diagnostics: Diagnostic[];
  trace: TraceReport | null;
  error?: ToolError | null;
}

export type MigrationChangeClass = "additive" | "backfill" | "destructive";

export interface MigrationChange {
  class: MigrationChangeClass;
  kind: string;
  entity: string;
  field?: string;
  detail?: string;
  transformation?: string;
}

export interface MigrationPlan {
  from_version: number | null;
  to_version: number;
  plan_hash: string;
  changes: MigrationChange[];
}

export interface MigrationPreviewResponse {
  valid: boolean;
  diagnostics: Diagnostic[];
  up_to_date: boolean;
  active_version: number | null;
  migrations: number | null;
  plan: MigrationPlan | null;
}

export interface MigrationRecordJson {
  from_version: number | null;
  to_version: number;
  plan_hash: string;
  status: string;
  message: string | null;
}

export interface MigrationApplyResponse extends MigrationPreviewResponse {
  applied: boolean;
  migration: MigrationRecordJson | null;
}
