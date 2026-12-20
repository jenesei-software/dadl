# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Model** -> decision: add `ViewThemeModel{mode:Option<ViewThemeMode>,tokens:BTreeMap<String,String>}`, ViewThemeMode{Light,Dark,System}, ViewLayoutKind{Stack,Grid,Columns}, `ViewComponentModel{entity,title?,description?,layout?,fields}`, `ViewSectionModel{title?,description?,layout?,fields?:Vec,components?:Vec<String>,sections?:Vec}`, ViewsModel adds theme:Option/components:BTreeMap, Form/Card add sections:Vec default empty; serde skips empty/None for canonical compatibility.
- **Analyzer** -> decision: extend validate_views allowed keys theme/components; validate_view_theme mode enum+token name matches_name(token,true) and non-empty string values; validate_view_components names/entity existence/optional title/description/layout/fields required allow computed true; validate_view_sections recursive sequence with allowed keys title/description/layout/fields/components/sections, fields validate allow_computed inherited (form false/card true), component existence + entity match, nested sections recursion, section must have fields/components/sections; page allowed adds sections on form/card; diagnostics DADL_INVALID_VIEW path-scoped.
- **Web runtime** -> decision: model.ts types; App themePreference localStorage dadl.theme or model theme.mode or system; matchMedia systemDark listener; resolved data-theme; inline style `--dadl-${token}`; Theme select aria-label Theme options System/Light/Dark; CSS defaults on .app-shell light and [data-theme=dark], core components override with var(); LayoutSections.tsx SectionsRenderer recursive stack/grid/columns with DisplayComponent labeled aria-label Component <name>; CardPage passes components and renders sections after main card fields; FormPage collects section fields recursively dedupes allFields for draft/visibility/payload, renders top fields + nested sections via renderField and components display.
- **Tests/docs** -> decision: analyzer test valid+canonical JSON+invalid diagnostics; web App test theme tokens/data-theme/select/localStorage + card component/nested sections + form section conditional field/submit payload; docs/language rules, docs/web-runtime behavior/theme/layouts, roadmap X-03 note.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Component nesting inside components / data-bound custom JS components | Dynamic custom UI | Components are reusable display field panels; arbitrary JS/custom components remain P-04 | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
