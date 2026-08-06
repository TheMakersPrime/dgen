# dgen protocols

## 1. Overview

dgen is a lightweight Dart code generation engine.

Its purpose is to provide a simple, deterministic and composable alternative to build_runner for the majority of Dart code generation use cases while significantly reducing setup complexity.

dgen is not intended to be a general-purpose build system.

## 2. Goals

The primary goals of dgen are:

* Minimize configuration complexity.
* Provide a simple and stable generator API.
* Support both opinionated and fully custom generators.
* Make code generation deterministic.
* Allow developers to compose generators from reusable building blocks.
* Keep the engine implementation independent from the public protocol.
* Provide an architecture that can support incremental generation in the future.

## 3. Non Goals

The following are explicitly outside the scope of dgen v1.

* General purpose build automation
* Arbitrary asset pipelines
* Cross-generator communication
* IDE integration
* Advanced diagnostics
* Incremental generation
* File watching
* Distributed builds
* Plugin ecosystems beyond Dart generators

These may be added in future versions without changing the public protocol.

## 4. Design Principles

#### 4.1 Public API First

Everything that dgen can generate internally must also be generatable through the public generator API.

No first-party generator receives privileged capabilities unavailable to users.

#### 4.2 Simplicity Before Power

The protocol should solve common Dart code generation problems with the least amount of conceptual overhead.

Features that significantly increase complexity without broad applicability should remain outside the core protocol.

#### 4.3 Composition Over Opinion

dgen provides reusable primitives.

Opinionated generators are compositions of those primitives.

Users remain free to replace or extend any part of the generation process.

#### 4.4 Deterministic Generation

Given identical inputs and configuration, dgen must always produce identical outputs.

Generated output must never depend on execution order, timing or runtime state.

#### 4.5 Separation of Responsibilities

The engine is responsible for orchestration.

Generators are responsible only for producing generated content.

Neither side should assume responsibilities belonging to the other.

## 5. Architecture

dgen consists of two primary components.

#### 5.1 Engine

The engine is responsible for:

* Discovering Dart source files.
* Parsing source code.
* Building metadata.
* Loading generator configuration.
* Invoking generators.
* Collecting generated output.
* Materializing output according to configuration.
* Formatting generated Dart.
* Writing generated files.
* Reporting diagnostics.

The engine never decides what code should be generated.

#### 5.2 Generator

A generator is user supplied Dart code.

A generator is responsible for:

* Receiving metadata.
* Reading annotation configuration.
* Producing generated text.

Generators do not:

* Read or write files.
* Format generated code.
* Coordinate with other generators.
* Know where generated code will be written.
* Know whether output will be generated directly or consolidated.

Generators are pure transformations.

``` Metadata -> Generator -> Generated Text ```

## 6. Metadata

The engine provides generators with a metadata representation of Dart source.

The protocol aims to expose sufficient information to implement the majority of existing code generators while remaining independent of any specific parser implementation.

Metadata should expose as much compile-time information as reasonably possible.

Examples include:

* libraries
* classes
* enums
* mixins
* extensions
* functions
* fields
* methods
* constructors
* parameters
* generic parameters
* documentation comments
* annotations
* annotation arguments
* inheritance
* interfaces
* modifiers
* nullability
* source locations

The exact metadata model is defined separately.

## 7. Generation

A generator receives metadata and produces generated text.

``` Metadata -> Generator -> Generated Text ```

The protocol intentionally separates generation from materialization.

Generators never determine how generated text becomes files.

## 8. Materialization

The engine materializes generated text according to project configuration.

The protocol supports multiple materialization strategies.

Examples include:

* Direct output (1:1)
* Consolidated output (n:1)

The selected strategy is determined by configuration.

Generators remain completely unaware of which strategy is being used.

Changing the materialization strategy must not require changes to generator implementations.

Whether the resulting project compiles remains the responsibility of the project author.

## 9. Configuration

Configuration describes how the engine executes generation.

Configuration may define:

* enabled generators
* materialization strategy
* output locations
* formatting options
* failure behavior
* future engine options

Configuration does not define generator logic.

## 10. Error Handling

Generation failures are configurable.

Default behavior:

Fail immediately and stop generation.

Optional behavior:

Continue generating remaining outputs while reporting all failures.

Diagnostics should clearly identify:

* generator
* source location
* failure reason

## 11. Formatting

All generated Dart code is formatted by the engine before being written.

Generators are only responsible for producing valid Dart source.

## 12. Opinionated Generators

dgen may provide built-in generators.

Examples include:

* data classes
* serialization
* copyWith
* equality
* toString

These generators are implemented using the same public API available to users.

They receive no privileged access.

## 13. Custom Generators

Users may implement completely custom generators.

Generators may:

* emit entirely custom Dart
* combine dgen primitives
* ignore dgen primitives entirely

The engine places no restrictions on generated content.

## 14. Future Compatibility

The protocol is designed to support future enhancements without requiring changes to existing generators.

Examples include:

* incremental generation
* build graph
* caching
* parallel execution
* watch mode
* richer diagnostics

These are implementation details of the engine and are intentionally excluded from the public protocol.

## 15. Guiding Philosophy

The engine transforms generated text into files.

Generators transform metadata into generated text.

Keeping these responsibilities separate keeps dgen simple, composable and extensible.

``` Dart Source -> Metadata -> Generator -> Generated Text -> Engine -> Generated Files ```
