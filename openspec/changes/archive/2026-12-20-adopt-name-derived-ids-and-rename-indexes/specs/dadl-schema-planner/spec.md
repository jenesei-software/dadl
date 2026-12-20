## ADDED Requirements

### Requirement: Name-derived id adoption planning

When current model entities/fields use name-derived logical ids and target keeps the
same physical names with explicit different ids, planner SHALL match them and emit
additive `AdoptEntityId`/`AdoptFieldId` changes instead of destructive drop/create,
while continuing constraint/field-change planning against the matched objects.

#### Scenario: Adopt name-derived entity and field ids

- **WHEN** current model declares `entity:note`/`field:note.title` names and target keeps note/title with explicit ids
- **THEN** plan contains additive adopt changes with from/to ids and no drop/create changes, and memory adapter applies it preserving stored records
