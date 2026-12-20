import type {
  IdentityResponseJson,
  PermissionActionKind,
  ViewActionKind,
} from "./model";

export interface PermissionHint {
  allowed: boolean;
  text: string;
}

export function actionPermissionKind(
  kind: ViewActionKind,
): PermissionActionKind | null {
  switch (kind) {
    case "create":
      return "create";
    case "view":
      return "read";
    case "edit":
      return "update";
    case "delete":
      return "delete";
    case "back":
      return null;
  }
}

export function permissionHint(
  identity: IdentityResponseJson | null | undefined,
  entity: string,
  kind: ViewActionKind,
): PermissionHint | null {
  if (!identity?.permissions_enabled) return null;
  const action = actionPermissionKind(kind);
  if (!action) return null;
  if (!identity.authenticated || !identity.role) {
    return {
      allowed: false,
      text: "Sign in or set an actor to use permissions",
    };
  }
  const role = identity.role;
  const hint = identity.actions?.[entity]?.[action];
  if (!hint || !hint.allowed) {
    return {
      allowed: false,
      text: `Role ${role} cannot ${action} ${entity}`,
    };
  }
  return { allowed: true, text: `Role ${role} can ${action} ${entity}` };
}

export function deniedPermissionHints(
  identity: IdentityResponseJson | null | undefined,
  entity: string,
  actions: Array<{ kind: ViewActionKind }>,
): string[] {
  const texts = new Set<string>();
  for (const action of actions) {
    const hint = permissionHint(identity, entity, action.kind);
    if (hint && !hint.allowed) {
      texts.add(hint.text);
    }
  }
  return [...texts];
}
