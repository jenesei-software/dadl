---
navTitle: "Concept & architecture"
---

# DADL --- concept and platform implementation plan

**Document version:** 0.1\
**Date:** December 17, 2026\
**Status:** preliminary technical concept

------------------------------------------------------------------------

## 1. Project idea

**DADL (Declarative Application Definition Language)** --- a declarative
language and technology platform for describing, validating, and executing
web applications based on a single model.

A developer describes an application in a declarative file. The platform reads
this description, validates its correctness, and provides a working
system: data model, relationships, API, rules, permissions, processes, and
user interface.

The goal is not merely to generate CRUD forms, but to create a universal
executable representation of an application in which structure and behavior
are defined by one consistent model.

### Main scenario

1.  The developer creates `dadl.yaml`.
2.  DADL loads and parses the description.
3.  It validates structure, types, references, expressions, and dependencies.
4.  It transforms the description into a normalized internal model.
5.  The runtime executes the model and serves the application.
6.  When the description changes, the platform re-analyzes the model and
    updates the application.

### Example

``` yaml
version: 1

application:
  id: issue-tracker
  name: Issue Tracker

entities:
  user:
    fields:
      name:
        type: string
        required: true
      email:
        type: email
        required: true
      role:
        type: reference
        target: role

  role:
    fields:
      name:
        type: string
        required: true

  issue:
    fields:
      title:
        type: string
        required: true
      assignee:
        type: reference
        target: user
      status:
        type: enum
        values:
          - open
          - in_progress
          - done
```

This example illustrates only the initial data model. Going forward,
the language should describe rules, computations, permissions, workflows,
views, and integrations.

------------------------------------------------------------------------

## 2. Main architectural decisions

### 2.1. Rust for the core

The recommended choice is **Rust for the main DADL engine**.

Rust is suitable for the core because it allows: - building
high-performance code without a garbage collector; - controlling ownership
of memory and object lifetimes; - strictly modeling states and data
variants through the type system; - safely performing parallel
processing where justified; - shipping the core as a library, CLI,
or standalone server; - exposing APIs to other languages via FFI or
WebAssembly when necessary.

Rust is especially appropriate for the components that form the platform's
computational core: - parser and normalizer; - semantic analyzer; -
type system; - reference resolution; - expression engine; - dependency
graph; - computation scheduler; - runtime.

**Caveat:** Rust by itself does not guarantee high speed for the entire
platform. Performance is also determined by algorithms, the
number of database calls, serialization, caching, and network latency. Do not
optimize before measurements exist.

### 2.2. Why not Go for the core

Go is a good choice for network services, APIs, background jobs, and
infrastructure components. It is easier to learn, compiles quickly,
and is convenient for concurrent server applications.

However, for DADL the main complexity lies not so much in network I/O
as in processing a complex model: typing, references, expressions,
graphs, and transformations. Here Rust provides stronger guarantees
at the type level and control over memory.

Go remains a reasonable alternative if the priority is team development
speed, ease of maintenance, and server infrastructure, rather
than maximum control over the core.

**Decision:** start with Rust and do not mix Rust and Go without a measurable
reason.

### 2.3. TypeScript and React for the interface

There is no need to move the entire project to Rust.

The recommended division: - Rust --- core, analysis, computations, and backend
runtime; - TypeScript --- developer tools and the integration
layer; - React --- the DADL Studio visual environment and rendering of interfaces
for described applications.

This preserves Rust's strengths in the core and allows using the
mature web development ecosystem for the UI.

In the future, the Rust core can be connected to other languages through a stable
API. For browser scenarios, WebAssembly can be considered separately, but
it should not be made a mandatory part of the first version.

------------------------------------------------------------------------

## 3. Language format: YAML or JSON

### Recommendation: YAML as the primary authoring format, JSON as the machine representation

For a person who describes an application by hand, YAML is usually
more convenient: - less syntactic noise; - no quotes around
most keys; - no mandatory commas and curly braces; -
nested structures are easy to read; - convenient to store in Git and
review changes.

JSON has other advantages: - unambiguous and strict syntax; -
simple support in virtually all languages; - convenient for APIs and data
exchange; - fewer ambiguities during parsing; - widely supported by
tools.

For DADL there is no need to choose only one format at all levels.

### Proposed scheme

``` text
dadl.yaml / dadl.yml
        |
        v
    YAML Parser
        |
        v
   YAML Value Tree
        |
        v
  Semantic Analyzer
        |
        v
  Application Model
        |
        +------> Runtime
        |
        +------> JSON Export
        |
        +------> Diagnostics
```

The internal representation must not depend on whether the source file was
YAML or JSON.

### Important YAML limitations

YAML is convenient to read, but it has characteristics that can become
a source of problems: - implicit type conversion; - ambiguity of
some scalar values; - anchors and aliases; - support for complex
keys; - differences between specification versions and parser
implementations.

To make DADL predictable, we need to define a **restricted YAML
profile** rather than accept all YAML capabilities indiscriminately.

Recommended rules: 1. Pin YAML 1.2. 2. Allow only
string keys. 3. Use a limited set of scalar types. 4.
Do not rely on implicit conversion of dates and numbers. 5. Prohibit or
strictly limit anchors and aliases in the first version. 6. Do not use
custom YAML tags. 7. For ambiguous values, require
explicit quotes. 8. After parsing, perform our own type and
semantic validation.

### File extension

Primary option: - `dadl.yaml` - `dadl.yml`

In the future, we can add: - `dadl.json` --- an alternative
machine-oriented format; - `dadl.lock` --- dependency version
locking, if a module and package system appears.

We should not introduce custom syntax until YAML
actually becomes a limitation.

------------------------------------------------------------------------

## 4. Internal representation --- Application Model

The key architectural principle: the source YAML is only a way of
writing the model. The runtime must not directly execute the YAML tree.

After parsing, a normalized internal representation is created --- the
**Application Model**.

It must contain: - application metadata; - entities and fields; - types
and constraints; - relationships and references; - expressions; - rules; -
permissions; - workflows; - views; - integrations; - versions and
object identifiers.

### Why this matters

The Application Model allows: - supporting multiple input
file formats; - validating application correctness centrally; -
separating the language from the runtime; - performing optimizations and caching; -
building the dependency graph; - exporting and transforming the model; -
changing DADL syntax without rewriting the engine.

Internal structures must be typed. We should not build the entire
platform on generic `Map<String, Any>` or arbitrary
JSON objects.

------------------------------------------------------------------------

## 5. Proposed architecture

``` text
                  DADL Source
                 YAML / JSON
                      |
                      v
              +---------------+
              |    Parser     |
              +---------------+
                      |
                      v
              +---------------+
              | Normalizer    |
              +---------------+
                      |
                      v
              +---------------+
              | Semantic      |
              | Analyzer      |
              +---------------+
                      |
                      v
              +---------------+
              | Application   |
              | Model (IR)    |
              +---------------+
                      |
          +-----------+-----------+
          |           |           |
          v           v           v
      Data Model  Expression   Dependency
       Engine       Engine      Engine
          |           |           |
          +-----------+-----------+
                      |
                      v
               Application
                  Runtime
                      |
          +-----------+-----------+
          |           |           |
          v           v           v
       Data/API   Permissions  Workflows
                      |
                      v
                  UI Runtime
                      |
                      v
                Web Application
```

### Main components

  Component            Purpose
  -------------------- ---------------------------------------------------
  Language             Format and rules of the DADL language
  Parser               YAML/JSON parsing
  Normalizer           Bringing the description to canonical form
  Application Model    Typed internal representation
  Semantic Analyzer    Validation of types, references, and rules
  Reference Resolver   Resolution of paths to fields and objects
  Expression Engine    Evaluation of expressions
  Dependency Engine    Dependency analysis and incremental recomputation
  Data Engine          Entities, relationships, constraints, and data operations
  Permission Engine    Permission checks
  Workflow Engine      States, transitions, and processes
  API Runtime          API and operation execution
  UI Runtime           Rendering of declarative interfaces
  Studio               Development and visual editing environment

------------------------------------------------------------------------

## 6. Design principles

### 6.1. Single source of truth

Rules must not be duplicated independently across frontend, backend, and the
database.

For example, an operation availability condition must have a single
semantics regardless of where it is checked. At the same time, the server is always
obliged to independently verify permissions and constraints: hiding
a button in the UI is not protection.

### 6.2. Static validation before launch

Before executing the model, the platform must detect: - unknown entities and
fields; - incompatible types; - invalid references; - cyclic
computations; - unknown functions; - invalid workflow transitions; -
contradictory definitions.

Errors must contain the path to the problematic element and a clear
message.

### 6.3. Safe execution

DADL must not execute arbitrary code from the application description.

Instead: - a limited set of operators and functions; -
typed expressions; - explicitly permitted integrations; - time and
computation depth limits; - server-side access control; - isolation of
untrusted application execution.

### 6.4. Interpretation before generation

The first version must execute the Application Model through the runtime.

Generating source code, SQL schemas, client SDKs, or
specialized executable artifacts can be added later if
it provides measurable advantages.

### 6.5. Versioning from the start

We need to provide for: - language version; - schema version; - model
migrations; - runtime compatibility; - explicit rules for feature
deprecation.

------------------------------------------------------------------------

## 7. Implementation plan

Development should proceed in vertical slices: each stage must produce
a working and verifiable result.

### Stage 1. Minimal language specification

Define: - the root structure of the application; - entities and fields; -
built-in types; - references; - constraints; - error format; - rules
of the YAML profile; - versioning.

**Result:** a specification document and several valid/invalid
examples.

### Stage 2. Rust Core and loader

Create a Rust workspace and implement: - YAML loading; - JSON
loading; - syntax validation; - conversion to typed
structures; - normalization; - diagnostics with paths to source elements.

**Result:** a CLI command that reads a file and outputs
the normalized model or a list of errors.

### Stage 3. Entities and references

Implement: - entity definitions; - field types; - relationships; - references
between entities; - nested paths such as `issue.assignee.role.name`; -
validation of reference correctness.

**Result:** a data model that can be validated statically.

### Stage 4. Expression Engine

Add: - literals; - references; - arithmetic; - comparisons; - logical
operations; - conditional expressions; - built-in functions; - execution
context; - expression typing.

**Result:** a safe evaluator of declarative expressions.

### Stage 5. Dependency Engine

Add: - dependency graph construction; - cycle detection; -
determination of computation order; - invalidation of dependent values; -
incremental recomputation.

**Result:** changing a source value recomputes only
the necessary dependent values.

### Stage 6. Data Engine and API

Add: - PostgreSQL connection; - record storage; - CRUD; -
filtering and sorting; - pagination; - validation; - transactions; - API.

**Result:** an application with a working data model and API.

### Stage 7. Permissions and Workflows

Add: - users and roles; - access policies; - operation
checks; - states and transitions; - actions on transitions; - execution
of business rules.

**Result:** server-side business logic defined by the model.

### Stage 8. UI Runtime

Add a React Runtime that receives view descriptions from the
Application Model and renders: - tables; - forms; - cards; -
navigation; - filters; - actions; - conditionally displayed elements.

**Result:** a full-fledged web application based on DADL.

### Stage 9. Developer Experience

Add: - dev server; - hot reload; - CLI; - project templates; -
model inspector; - dependency graph viewer; - expression debugging; -
documentation; - editor in DADL Studio.

------------------------------------------------------------------------

## 8. First demo project

The first target example is an **Issue Tracker**, a simplified task
management system.

Entities: - User; - Role; - Project; - Issue; - Comment.

Features: - relationships between tasks, projects, and users; -
nested references; - task table; - create and edit form; -
filtering; - computed values; - status change rules; -
access permissions; - workflow `Open → In Progress → Done`.

Readiness criterion for the first end-to-end prototype:

> A developer describes the Issue Tracker in DADL, runs a single command, and
> gets a working web application with a database, API, interface, and
> basic business logic.

There is no need to try to cover all possible application types in the first version.

------------------------------------------------------------------------

## 9. Proposed stack

  Area                    Choice
  ----------------------- -----------------------------------------------
  Core                    Rust
  Description format      YAML 1.2, restricted profile
  Additional format       JSON
  Internal model          Typed Rust structures
  Serialization           Serde ecosystem
  Backend Runtime         Rust
  Database                PostgreSQL
  UI Runtime              React + TypeScript
  Studio                  React + TypeScript
  CLI                     Rust
  WebAssembly             Possible future direction
  Monorepo                Cargo workspace + pnpm workspace for frontend

Concrete libraries should be chosen during implementation of each
component, after checking currency, support, and limitations. We should not
lock down the entire set of dependencies before a minimal prototype exists.

------------------------------------------------------------------------

## 10. Proposed repository structure

``` text
dadl/
├── crates/
│   ├── dadl-language/
│   ├── dadl-parser/
│   ├── dadl-model/
│   ├── dadl-normalizer/
│   ├── dadl-analyzer/
│   ├── dadl-types/
│   ├── dadl-references/
│   ├── dadl-expressions/
│   ├── dadl-dependencies/
│   ├── dadl-data/
│   ├── dadl-permissions/
│   ├── dadl-workflows/
│   ├── dadl-runtime/
│   └── dadl-cli/
│
├── apps/
│   ├── studio/
│   └── web-runtime/
│
├── examples/
│   └── issue-tracker/
│
├── specs/
│   ├── language/
│   └── application-model/
│
├── docs/
│
├── Cargo.toml
├── pnpm-workspace.yaml
└── README.md
```

This is the target structure, not a requirement to create all packages on day one.
To start, a few crates are enough: parser, model, analyzer, and CLI.

------------------------------------------------------------------------

## 11. What not to do at the beginning

1.  Do not write custom syntax instead of YAML without a specific
    need.
2.  Do not mix the source description and the internal model.
3.  Do not execute arbitrary JavaScript or other code from DADL.
4.  Do not build a visual constructor before the core works.
5.  Do not try to support all databases and
    backend platforms at once.
6.  Do not create dozens of microservices: a modular monolith is better at first.
7.  Do not optimize performance without benchmarks.
8.  Do not generate all of the application's source code until the
    necessity of that approach is proven.
9.  Do not turn YAML into an unstructured set of arbitrary
    dictionaries.
10. Do not assume that a single declarative model will automatically solve all
    consistency problems: each layer needs explicit execution rules
    and boundaries of responsibility.

------------------------------------------------------------------------

## 12. Final decisions

  -----------------------------------------------------------------------
  Question                            Decision
  ----------------------------------- -----------------------------------
  Core language                       Rust

  Go                                  Do not use in the first-version
                                      core; keep as a possible
                                      alternative for individual services

  Primary format                      YAML 1.2 with restrictions

  JSON                                Support as an alternative
                                      format and machine representation

  Internal model                      Independent typed
                                      Application Model

  Backend                             Rust Runtime

  Frontend                            React + TypeScript

  Database                            PostgreSQL

  Execution                           Interpretation of the model at the first
                                      stage

  Code generation                     Later, if there is a practical
                                      reason

  First demonstration                 Issue Tracker

  First goal                          YAML → Parser → Application Model →
                                      Analyzer → CLI
  -----------------------------------------------------------------------

## 13. Immediate concrete tasks

The first working sprint should end not with an interface or a server, but with
minimal language tooling.

1.  Create the repository and Cargo workspace.
2.  Describe the minimal specification of `dadl.yaml`.
3.  Define the typed Application Model structures.
4.  Implement YAML and JSON loading.
5.  Implement normalization of the input document.
6.  Add validation of required fields and unknown properties.
7.  Produce clear errors with paths, for example
    `entities.issue.fields.assignee.target`.
8.  Prepare several examples of valid and invalid applications.
9.  Set up tests and CI.

**First milestone:** the command `dadl check ./dadl.yaml` successfully validates
the application description and reports errors. This is a small but correct
foundation for the entire future platform.

------------------------------------------------------------------------

## Conclusion

DADL should be built as a standalone platform with a Rust core and a
format-independent internal representation.

YAML is a convenient format for authoring descriptions, JSON is a useful
exchange and compatibility format. Both must be transformed into a single
Application Model.

The main architectural decision is not Rust itself and not YAML itself,
but the separation of **the description language, internal model, static
analysis, and runtime**. That is what will make it possible to evolve the platform without
tying it to a specific syntax, UI framework, or database.
