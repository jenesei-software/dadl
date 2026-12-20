export type FieldType =
  | "string"
  | "email"
  | "text"
  | "integer"
  | "decimal"
  | "boolean"
  | "date"
  | "datetime"
  | "enum"
  | "reference";

export interface FieldModel {
  id: string;
  type: FieldType;
  required: boolean;
  unique: boolean;
  values?: string[];
  target?: string;
  default?: unknown;
  computed?: string;
}

export interface EntityModel {
  id: string;
  fields: Record<string, FieldModel>;
}

export interface ApplicationMeta {
  id: string;
  name: string;
}

export interface ApplicationModel {
  version: number;
  application: ApplicationMeta;
  entities: Record<string, EntityModel>;
  permissions?: unknown;
  workflows?: Record<string, unknown>;
  views?: ViewsModel;
}

export interface ViewsModel {
  default: string;
  navigation: NavigationItemModel[];
  pages: Record<string, ViewPageModel>;
  theme?: ViewThemeModel;
  components?: Record<string, ViewComponentModel>;
}

export type ViewThemeMode = "light" | "dark" | "system";

export interface ViewThemeModel {
  mode?: ViewThemeMode;
  tokens?: Record<string, string>;
}

export type ViewLayoutKind = "stack" | "grid" | "columns";

export interface ViewComponentModel {
  entity: string;
  title?: string;
  description?: string;
  layout?: ViewLayoutKind;
  fields: ViewFieldModel[];
}

export interface ViewSectionModel {
  title?: string;
  description?: string;
  layout?: ViewLayoutKind;
  fields?: ViewFieldModel[];
  components?: string[];
  sections?: ViewSectionModel[];
}

export interface NavigationItemModel {
  label: string;
  view: string;
}

export type ViewPageModel = TablePageModel | FormPageModel | CardPageModel;

export interface TablePageModel {
  type: "table";
  entity: string;
  title: string;
  columns: ViewFieldModel[];
  filters?: ViewFilterModel[];
  actions?: ViewActionModel[];
}

export interface FormPageModel {
  type: "form";
  entity: string;
  title: string;
  fields: ViewFieldModel[];
  submit_label?: string;
  cancel_view?: string;
  sections?: ViewSectionModel[];
}

export interface CardPageModel {
  type: "card";
  entity: string;
  title: string;
  fields: ViewFieldModel[];
  actions?: ViewActionModel[];
  sections?: ViewSectionModel[];
}

export interface ViewFieldModel {
  field: string;
  label?: string;
  visible_when?: ViewConditionModel;
}

export interface ViewFilterModel {
  field: string;
  label?: string;
  operators: ViewFilterOperator[];
}

export type ViewFilterOperator =
  | "eq"
  | "ne"
  | "lt"
  | "lte"
  | "gt"
  | "gte"
  | "in"
  | "isnull";

export interface ViewActionModel {
  kind: ViewActionKind;
  label?: string;
  view?: string;
  visible_when?: ViewConditionModel;
}

export type ViewActionKind = "create" | "view" | "edit" | "delete" | "back";

export interface ViewConditionModel {
  field: string;
  op: ViewConditionOp;
  value?: unknown;
}

export type ViewConditionOp =
  | "eq"
  | "ne"
  | "lt"
  | "lte"
  | "gt"
  | "gte"
  | "in"
  | "isnull";

export interface RecordJson {
  id: string;
  version: number;
  extra: unknown;
  fields: Record<string, unknown>;
  computed: Record<string, unknown>;
}

export interface PageJson {
  items: RecordJson[];
  total: number;
  limit: number;
  offset: number;
}

export interface HistoryEntryJson {
  id: number;
  entity: string;
  record_id: string;
  from: string;
  to: string;
  actor_id: string | null;
  actor_role: string | null;
  occurred_at: string;
}

export interface HistoryPageJson {
  items: HistoryEntryJson[];
  total: number;
  limit: number;
  offset: number;
}

export interface RefreshResponseJson {
  token_type: string;
  access_token: string;
  refresh_token: string;
  expires_in: number;
  actor_id: string;
}

export interface OidcConfigJson {
  enabled: boolean;
  issuer?: string | null;
  authorization_endpoint?: string;
  client_id?: string;
  redirect_uri?: string;
  scopes?: string;
  response_type?: string;
  code_challenge_method?: string;
}

export interface OidcTokenResponseJson {
  access_token: string;
  refresh_token?: string;
  id_token?: string;
  token_type?: string;
  expires_in?: number;
  scope?: string;
}

export type PermissionActionKind = "create" | "read" | "update" | "delete";

export interface IdentityActionHint {
  allowed: boolean;
  fields?: string[] | null;
}

export interface IdentityResponseJson {
  authenticated: boolean;
  actor_id: string | null;
  role: string | null;
  permissions_enabled: boolean;
  actions: Record<
    string,
    Partial<Record<PermissionActionKind, IdentityActionHint>> | undefined
  >;
}

export interface QueryFilterJson {
  field: string;
  op: ViewFilterOperator;
  value?: unknown;
}

export interface QueryBodyJson {
  filters?: QueryFilterJson[];
  sort?: Array<{ field: string; direction: "asc" | "desc" }>;
  limit?: number;
  offset?: number;
}

export interface ViewRoute {
  pageId: string;
  recordId?: string;
  mode?: "create" | "edit";
}
