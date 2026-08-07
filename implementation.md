# dgen Implementation Document

Status: Draft (v0.1)

This document describes how dgen is implemented. Unlike the protocol document, which defines what dgen is capable of, this document focuses on the architecture, implementation decisions, and the rationale behind those decisions.

This is a living document and will evolve alongside the project.

## 1. Goals

The goal of dgen is to provide a lightweight, extensible, and fast code generation framework for Dart.

Unlike build_runner, dgen intentionally limits its scope. It does not attempt to become a general-purpose build system. Instead, it focuses solely on parsing Dart source code, exposing rich metadata to user-defined generators, and writing generated output to disk.

The philosophy of dgen is to provide powerful primitives while avoiding unnecessary opinions. Wherever possible, dgen should provide building blocks instead of enforcing architectures.

### Design Goals

* Fast execution.
* Minimal configuration.
* Simple mental model.
* Easy to extend.
* Deterministic output.
* Rich metadata.
* Small public API.
* Maximum flexibility for generator authors.

### Non Goals

The following are explicitly outside the scope of the MVP.

* Replacing build_runner as a general build system.
* Becoming a Dart compiler.
* Performing semantic analysis.
* Managing project dependencies.
* Supporting arbitrary build pipelines.
* Cross-generator communication.

## 2. High-Level Architecture

The project is divided into two independent components.

```
dgen/
├── engine/
└── toolkit/
```

Although both belong to the same project, they serve entirely different purposes.

### Engine

The Engine is implemented in Rust.

It is responsible for executing the entire generation pipeline.

The engine parses Dart source code, extracts metadata, invokes generators, plans outputs, and writes generated files.

The engine owns execution.

### Toolkit

The Toolkit is implemented in Dart.

It provides the APIs used by developers when writing generators.

The toolkit contains:

* Metadata classes
* Generator interfaces
* Annotation definitions
* Helper utilities
* Opinionated generation helpers

The toolkit does not execute generators.

Instead, it provides the building blocks required to implement them.

User generators are not part of the toolkit.

They live inside the user’s own project and simply depend on the toolkit package.

## 3. Repository Structure

Current repository layout.

```
dgen/
├── engine/
├── toolkit/
└── docs/
```

Additional directories may be introduced as the project grows, but the separation between the engine and toolkit should remain.

## 4. Engine

The engine is the heart of dgen.

Its responsibility is orchestration.

It owns every stage of the build pipeline.

Current responsibilities include:

* CLI
* Project discovery
* Configuration loading
* Source discovery
* Parsing
* Metadata extraction
* Generator orchestration
* Output planning
* File writing
* Formatting
* Diagnostics

Future responsibilities include:

* Incremental builds
* Build graph
* File watching
* Parallel execution
* Persistent caching

The engine intentionally knows nothing about user-defined generation logic beyond invoking it and receiving generated output.

## 5. Toolkit

The toolkit defines the public programming model of dgen.

Everything a generator author interacts with should come from this package.

Responsibilities include:

* Public metadata API
* Generator interfaces
* Annotation definitions
* Helper APIs
* Opinionated generation helpers
* Utility functions

The toolkit should remain lightweight.

Its purpose is to make writing generators easier, not to perform generation itself.

## 6. Parsing

### Parser

dgen uses `tree-sitter` as its parsing engine.

Reasons for choosing tree-sitter:

* Mature ecosystem
* Excellent Rust support
* Incremental parsing
* High performance
* Replaceable implementation

Tree-sitter itself does not understand Dart.

Instead, it consumes a Dart grammar.

### Dart Grammar

The MVP uses `tree-sitter-dart-orchard`.

Reasons:

* Active maintenance
* Modern Dart syntax support
* Proper Cargo crate
* Community maintained
* Fork of the original tree-sitter-dart grammar

Although Orchard originated as a fork, dgen does not rely on any specific implementation details of the grammar.

The grammar is considered an implementation detail.

### Future Semantic Parsing

The MVP intentionally uses syntax parsing only.

Semantic parsing is deferred until after v1.

The metadata model has been designed so that semantic information can be added later without breaking generator APIs.

## 7. Metadata Model

The metadata model is the most important abstraction in dgen.

Generators never interact directly with:

* tree-sitter nodes
* AST objects
* parser internals

Instead, they receive dgen metadata objects.

This abstraction exists for two reasons.

First, it decouples generators from the parser implementation.

Second, it allows the parser to evolve without affecting existing generators.

The metadata model forms the stable public API of dgen.

The parser does not.

## 8. Generator Contract

The generator contract is intentionally minimal.

```
Metadata
    ↓
Generator
    ↓
String
```

A generator receives metadata and returns a single string.

The returned string is considered opaque by the engine.

The engine does not parse, validate, or interpret its contents.

This design was chosen after considering richer return types containing metadata, imports, merge hints, and other structured information.

Those approaches were rejected because they require dgen to understand the semantics of generated output.

Instead, dgen only transports strings.

This allows generators to produce:

* Dart code
* JSON
* Markdown
* SQL
* GraphQL
* Documentation
* Intermediate representations
* Any arbitrary textual format

The meaning of the generated string belongs entirely to user-defined generation logic.

## 9. Build Pipeline

The engine executes generation using the following pipeline.

```
Project Discovery
        ↓
Parsing
        ↓
Metadata Extraction
        ↓
Generator Execution
        ↓
Output Planning
        ↓
File Writing
        ↓
Formatting
        ↓
Diagnostics
```

Each stage owns exactly one responsibility.

Maintaining this separation is a core architectural principle.

### Project Discovery

Responsibilities:

* Locate project root.
* Read configuration.
* Discover source files.
* Ignore generated files.

Output:

A complete description of the project.

### Parsing

Responsibilities:

* Parse Dart source.
* Produce syntax trees.
* Report syntax errors.

Output:

Abstract syntax trees.

Metadata Extraction

Responsibilities:

* Walk syntax trees.
* Build metadata.
* Resolve annotations.
* Extract documentation.
* Record source locations.

Output:

dgen metadata.

### Generator Execution

Responsibilities:

* Invoke user generators.
* Pass metadata.
* Collect returned strings.

The engine never interprets generated output.

### Output Planning

The output planner decides how generated strings become output files.

The planner is responsible for implementing generation strategies.

Generators are unaware of which strategy is used.

### File Writing

Responsibilities:

* Create directories.
* Write files.
* Invoke formatter.
* Produce diagnostics.

## 10. Output Strategies

dgen currently defines two output strategies.

### 1:1

Each generated string becomes exactly one output file.

Example:

```
User.dart
↓
User.g.dart
```

### n:1

Multiple generated strings are consolidated into one output.

Example:

```
User.dart
Order.dart
Product.dart
↓
models.dart
```

The strategy is configured by the user.

It is never determined by the generator.

This separation allows the same generator to participate in either strategy without modification.

The engine remains completely agnostic to the meaning of generated output.

## 11. Formatting

The engine formats generated Dart files before writing them.

Formatting is considered an implementation detail of the output stage.

Support for additional output formats may be added in the future.

## 12. Error Handling

The default behaviour is fail-fast.

If a generator fails, generation stops immediately.

Future versions may allow configurable failure strategies, including:

* Fail immediately.
* Continue generation while reporting failures.
* Skip failed generators.

This behaviour will be configurable.

## 13. Design Principles

### Engine Owns Execution

The engine executes builds.

It owns the entire generation lifecycle.

### Toolkit Owns Authoring APIs

The toolkit exists solely to help developers write generators.

It never performs generation itself.

### Parser Independence

The parser is replaceable.

The metadata model is not.

### Opaque Generated Output

Generated output belongs entirely to generators.

The engine only transports strings.

### Strategy Independence

Output strategy is independent from generator implementation.

Generators should never need to know how their output will eventually be written.

### Minimal Contracts

Every interface inside dgen should expose the smallest contract capable of solving the problem.

Smaller contracts produce simpler implementations and fewer long-term compatibility issues.

## 14. Deferred Features

The following items are intentionally postponed beyond the MVP.

* Semantic parsing
* Incremental builds
* Build graph
* Persistent cache
* File watching
* Parallel generation
* Advanced diagnostics
* Cross-generator communication
* Plugin ecosystem
* Performance optimizations

The architecture should remain flexible enough to accommodate these features without requiring breaking API changes.

## 15. Terminology

| Term      | Meaning                                                        |
|-----------|----------------------------------------------------------------|
| Engine    | Rust implementation responsible for executing generation       |
| Toolkit   | Dart package providing APIs and helpers for writing generators |
| Generator | User-defined logic that transforms metadata into a string      |
| Metadata  | Stable data model exposed by the engine                        |
| Strategy  | Defines how generated strings become output files (1:1 or n:1) |
| Parser    | Internal implementation responsible for parsing Dart source    |

### Guiding Philosophy

The design of dgen can be summarized in a single sentence.

The engine provides metadata, generators produce strings, and strategies decide how those strings become files.

Everything else is an implementation detail.
