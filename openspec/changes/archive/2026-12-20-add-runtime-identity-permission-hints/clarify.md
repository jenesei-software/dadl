# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Access/runtime** -> decision: access::resolve_identity treats resolve_actor_id/resolve_actor errors as unauthenticated (returns Ok(None)); if permissions none and actor id resolved returns Some((id,None)). GET /api/auth/me handler builds permissions_enabled from model.permissions; actions per entity policy over [Create,Read,Update,Delete] using policy.policy(action): allowed=roles any "*" or == role, fields=policy.fields; no role/unauth -> actions empty (frontend treats all denied when authenticated false with permissions enabled? Hint layer: if !authenticated -> hint denied "Authentication required for <action> <entity>"? Could show; tests maybe identity authenticated true denied delete only. Let's make permissionHint if permissions_enabled && !authenticated return {allowed:false,text:"Sign in / set actor for permissions"}; if authenticated role present and no policy/action hint -> denied; if hint allowed false -> text `Role ${role} cannot ${action} ${entity}`; allowed true -> {allowed:true,text}`. If identity null/undefined or permissions_enabled false -> null no change.
- **Web API/types** -> decision: IdentityActionHint{allowed:boolean,fields?:string[]|null}; IdentityResponseJson{authenticated,actor_id,role,permissions_enabled,actions:Record<string,Record<string,IdentityActionHint>|undefined>}; api.identity GET /api/auth/me.
- **Web App** -> decision: state identity:IdentityResponseJson|null; effect on [api,actor,token] fetch identity catch set null; topbar role hint span role=status class role-hint showing `Role: ${role}` when authenticated & permissions; or `Permissions: not signed in` when permissions_enabled && !authenticated? maybe show `Role: none`; we'll show `Role: ${identity.role}` if role else `Role: not authenticated`. Pass identity to TablePage/CardPage/FormPage.
- **permissions.ts** -> decision: actionPermissionKind maps create->create, view->read, edit->update, delete->delete, back->null; permissionHint(identity,entity,kind) returns null if !identity?.permissions_enabled; if !identity.authenticated -> denied "Sign in / set actor to use permissions"; map action; hint=identity.actions?.[entity]?.[action]; if !hint || !hint.allowed -> denied text `Role ${role} cannot ${action} ${entity}`; else allowed text `Role ${role} can ${action} ${entity}`. helper deniedSummary(identity,entity,actions) unique texts for denied.
- **Pages** -> decision: Table top actions/row actions map hint; button disabled if hint && !hint.allowed, title hint?.text; show hint summary paragraph `.permission-hints` listing denied action texts; Card actions same; Form submit button mapped create/update disabled with hint + summary; existing tests identity null unaffected. Prop optional identity?: IdentityResponseJson|null.
- **Tests/docs** -> decision: record_field_permissions test admin/member /api/auth/me fields/actions; web FakeApi identity property and handler GET /api/auth/me returns identity if set else 404; new web test with admin actor + identity admin allowed read/create but denied update/delete -> role badge, "Role admin cannot update issue" visible, New Issue enabled, Edit/Delete disabled with title, view Open enabled; maybe form New Issue allowed; docs runtime/web-runtime/roadmap X-03 complete.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Per-record where condition hints | Dynamic hints | Static role/action hints only; server enforces where on requests | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
