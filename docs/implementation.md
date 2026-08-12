# dgen Implementation Document

#### Status: Draft (v0.2)

This document describes how dgen is implemented. Unlike the protocol document, which defines what dgen is capable of, this document focuses on the architecture, implementation decisions, execution flow, and the rationale behind those decisions.

This is a living document and will evolve alongside the project.

## 1. Goals

The goal of dgen is to provide a lightweight, extensible, and fast code generation framework for Dart.

Unlike build_runner, dgen intentionally limits its scope. It does not attempt to become a general-purpose build system. Instead, it focuses primarily on parsing Dart source code, exposing rich metadata to user-defined generators, and writing generated output to disk.

The philosophy of dgen is to provide powerful primitives while avoiding unnecessary opinions. Wherever possible, dgen should provide building blocks instead of enforcing architectures.

### Design Goals

* Fast execution.
* Minimal configuration.
* Simple mental model.
* Easy to extend.
* Easy generator authoring.
* Deterministic output.
* Rich metadata.
* Small public API.
* Maximum flexibility for generator authors.
* Clear separation between the engine and user-defined generation logic.

### Non Goals

The following are explicitly outside the scope of the MVP.

* Replacing build_runner as a general build system.
* Becoming a Dart compiler.
* Performing semantic analysis.
* Managing project dependencies.
* Supporting arbitrary build pipelines.
* Cross-generator communication.

## 2. High-Level Architecture

The dgen implementation consists of two primary components.

```
dgen/
├── engine/
└── toolkit/
```

The two components have fundamentally different responsibilities.

```
┌─────────────────────────────────────────────┐
│                 User Project                │
│                                             │
│  Generators + DgenRegistry + configuration  │
└──────────────────────┬──────────────────────┘
                       │
                       │ Dart worker
                       ▼
┌─────────────────────────────────────────────┐
│                   Toolkit                   │
│                                             │
│  Worker runtime                             │
│  Generator interfaces                       │
│  Metadata types                             │
│  Registry                                   │
│  Builder interfaces                         │
└──────────────────────┬──────────────────────┘
                       │
                 stdin/stdout
                       │
                       ▼
┌─────────────────────────────────────────────┐
│                   Engine                    │
│                                             │
│  Project discovery                          │
│  Configuration                              │
│  Parsing                                    │
│  Metadata extraction                        │
│  Generator orchestration                    │
│  Output planning                            │
│  File writing                               │
│  Cleanup                                    │
└─────────────────────────────────────────────┘
```

### Engine

The Engine is implemented in Rust.

It is responsible for executing the generation pipeline and owns the project-level execution lifecycle.

The engine does not directly execute user generators.

Instead, it starts a Dart worker belonging to the user’s project and communicates with that worker.

### Toolkit

The Toolkit is implemented in Dart.

It provides the APIs and runtime required by developers when writing generators.

The toolkit contains:

* Metadata classes
* Generator interfaces
* Builder interfaces
* Annotation definitions
* DgenRegistry
* Worker runtime
* Helper utilities
* Opinionated generation helpers

The toolkit does not contain user generators.

User generators live inside the user’s own project and depend on the toolkit package.

## 3. Engine and Worker Boundary

The most important architectural boundary in dgen is the separation between the Rust engine and the Dart worker.

The engine owns orchestration.

The worker owns Dart execution.

This allows the engine to remain independent of the user’s Dart generator implementation.

```
Engine
  │
  │ starts worker
  ▼
Dart Worker
  │
  │ invokes user generators
  ▼
User Generators
```

The worker is a long-running process.

The engine communicates with it through the worker’s standard input and standard output.

Standard error is reserved for diagnostics and human-readable logging.

```
Engine ───── stdin ─────► Worker
Engine ◄──── stdout ───── Worker
Engine ◄──── stderr ───── Worker
             diagnostics
```

The worker remains alive while the engine performs a generation run.

## 4. Worker

The worker is the runtime bridge between the Rust engine and user-defined Dart generators.

The worker is implemented using the dgen toolkit.

A user’s project provides a worker entry point that initializes its DgenRegistry.

For example:

```dart
void main(List<String> arguments) {
  DgenRegistry(
    entries: [
      DgenEntry(
        generator: StateGenerator(),
      ),
      DgenEntry(
        generator: ModelGenerator(),
        supportingBuilder: Merger(),
      ),
    ],
  ).run();
}
```

The registration code is executed once when the worker starts.

The worker then remains alive and waits for requests from the engine.

The engine does not repeatedly start the user’s Dart process for each piece of metadata.

Instead:

```
Start worker
    ↓
Worker initializes registry
    ↓
Worker reports configuration
    ↓
Worker waits for metadata
    ↓
Engine sends metadata
    ↓
Worker invokes generators
    ↓
Worker returns generated output
    ↓
Engine sends more metadata
    ↓
...
    ↓
Engine signals completion
    ↓
Worker flushes supporting builders
    ↓
Worker returns final output
    ↓
Worker exits
```

This allows generator instances and supporting builders to maintain state for the duration of a generation run.

## 5. Registration

User-defined generators are registered through DgenRegistry.

A registry contains one or more DgenEntry objects.

Each entry associates a generator with optional configuration and an optional supporting builder.

Conceptually:

```
DgenRegistry
    │
    ├── DgenEntry
    │      ├── Generator
    │      └── configuration
    │
    └── DgenEntry
           ├── Generator
           ├── SupportingBuilder
           └── configuration
```

A generator may be registered independently:

```
DgenEntry(
  generator: StateGenerator(),
)
```
or together with a supporting builder:

```
DgenEntry(
  generator: ModelGenerator(),
  supportingBuilder: Merger(),
)
```

The registry is therefore the user’s declaration of:

* Which generators are available.
* Which supporting builder belongs to a generator.
* How generated output should be configured.
* Which source locations should be scanned.
* Which output type should be produced.

The engine does not parse the user’s Dart registration source code to discover this information.

Instead, the worker executes the registration code and reports the resulting configuration to the engine.

This avoids requiring the engine to understand arbitrary Dart code or impose a rigid registration-file structure.

## 6. Configuration Discovery

The engine must first discover how the user’s project exposes its worker.

The project’s package configuration is used to locate the worker entry point.

Once the worker has been started, the Dart runtime executes the user’s registration code.

The resulting configuration is serialized into the dgen communication protocol and sent to the engine.

Conceptually:

```
pubspec / project discovery
          ↓
find worker entry point
          ↓
start Dart worker
          ↓
DgenRegistry executes
          ↓
registry configuration
          ↓
JSON message
          ↓
Rust engine
```

This means the engine does not need to understand every possible way a user could construct their registry in Dart.

Dart executes Dart.

The worker resolves the actual configuration.

The engine consumes the resulting configuration.

## 7. Engine ↔ Worker Communication

The engine and worker communicate using standard input and standard output.

The communication is stream-based.

The transport itself does not guarantee that a complete message will arrive in one read operation. Therefore, dgen defines message framing.

### Message Framing

dgen uses newline-delimited JSON.

Each protocol message is serialized as a single-line JSON value followed by an LF (\n) delimiter.

Conceptually:

```
JSON message 1\n
JSON message 2\n
JSON message 3\n
```

For example:

```
{"type":"metadata","data":{...}}\n
{"type":"metadata","data":{...}}\n
{"type":"finish"}\n
```

The newline is the protocol delimiter.

Newlines that are part of message data are escaped during JSON serialization and therefore do not become message delimiters.

Why newline-delimited JSON

Newline-delimited JSON was chosen because:

* The protocol payload is JSON.
* No general-purpose binary transport is required.
* No custom length-based framing parser is required.
* The framing implementation is simple.
* Messages are easy to inspect during development.
* Rust and Dart both have straightforward stream APIs.
* The transport remains sufficient for the requirements of the MVP.

The protocol payload schema itself is defined separately from the transport/framing mechanism.

### Standard Error

stderr is not part of the dgen protocol.

The worker may write human-readable logs and diagnostics to stderr.

Protocol messages must be written exclusively to stdout.

This prevents debugging output from corrupting protocol communication.

## 8. Generation Pipeline

The generation pipeline is now split between the engine and worker.

```
Project Discovery
        ↓
Worker Startup
        ↓
Registry Configuration
        ↓
Configuration Exchange
        ↓
Source Discovery
        ↓
Parsing
        ↓
Metadata Extraction
        ↓
Metadata → Worker
        ↓
Generator Execution
        ↓
Generated Output → Engine
        ↓
Output Planning
        ↓
File Writing
        ↓
Cleanup / Diagnostics
```

The engine remains responsible for project-level orchestration.

The worker remains responsible for invoking Dart generation logic.

## 9. Project Discovery

The engine is responsible for discovering the user’s project.

Responsibilities include:

* Locate project root.
* Read project/package configuration.
* Locate the worker entry point.
* Start the worker.
* Receive generator configuration.
* Discover source files.
* Apply scan/include/exclude configuration.
* Ignore generated files where appropriate.

The engine does not need to parse the Dart source containing the registry.

The registry is executed by Dart and its resulting configuration is communicated to the engine.

## 10. Parsing

### Parser

dgen uses tree-sitter as its parsing engine.

Reasons for choosing tree-sitter:

* Mature ecosystem.
* Excellent Rust support.
* Incremental parsing.
* High performance.
* Replaceable implementation.

`Tree-sitter` itself does not understand Dart.

Instead, it consumes a Dart grammar.

### Dart Grammar

The MVP uses `tree-sitter-dart-orchard`.

Reasons:

* Active maintenance.
* Modern Dart syntax support.
* Proper Cargo crate.
* Community maintained.
* Fork of the original tree-sitter-dart grammar.

Although Orchard originated as a fork, dgen does not rely on any specific implementation details of the grammar.

The grammar is considered an implementation detail.

### Future Semantic Parsing

The MVP intentionally uses syntax parsing only.

Semantic parsing is deferred until after v1.

The metadata model has been designed so that semantic information can be added later without breaking generator APIs.

## 11. Metadata Model

The metadata model is the most important abstraction in dgen.

Generators never interact directly with:

* tree-sitter nodes.
* AST objects.
* parser internals.

Instead, they receive dgen metadata objects.

This abstraction exists for two reasons.

First, it decouples generators from the parser implementation.

Second, it allows the parser to evolve without affecting existing generators.

The metadata model forms the stable public API of dgen.

The parser does not.

### Metadata Flow

Metadata is produced by the engine.

Metadata is sent to the worker incrementally rather than requiring the entire project’s metadata set to be sent in one message.

Conceptually:

```
Source files
    ↓
Parser
    ↓
Metadata #1 ──────► Worker
Metadata #2 ──────► Worker
Metadata #3 ──────► Worker
...
```

This allows the worker to process metadata incrementally and allows supporting builders to accumulate state.

## 12. Generator Contract

The generator contract remains intentionally minimal.

Conceptually:

```
Metadata
    ↓
Generator
    ↓
String
```

A generator receives metadata and produces generated textual output.

The returned string is considered opaque by the engine.

The engine does not parse or interpret generated output.

This allows generators to produce:

* Dart code.
* JSON.
* Markdown.
* SQL.
* GraphQL.
* Documentation.
* Intermediate representations.
* Any other textual format.

The meaning of generated output belongs entirely to user-defined generation logic.

## 13. Generator Execution

Generators are executed by the Dart worker, not by the Rust engine.

The engine determines which metadata needs to be processed and sends it to the worker.

The worker determines which registered generators are applicable to that metadata.

Conceptually:

```
Engine
  │
  │ Metadata
  ▼
Worker
  │
  ├── StateGenerator
  │
  ├── ModelGenerator
  │
  └── ...
```

The worker returns generated output to the engine.

The engine does not need to understand how the generator produced that output.

## 14. Supporting Builders

A generator may optionally be paired with a supporting builder.

Example:

```dart
DgenEntry(
  generator: ModelGenerator(),
  supportingBuilder: Merger(),
)
```

A supporting builder exists when generated output must be accumulated or transformed before becoming a final output.

This allows the generator to operate on individual metadata objects while the builder handles aggregation.

For example:

```
Metadata #1
    ↓
ModelGenerator
    ↓
output #1
    │
    ├─────────────┐
                  │
Metadata #2       │
    ↓             │
ModelGenerator    │
    ↓             │
output #2         │
    │             │
    └───────┬─────┘
            ↓
         Merger
            ↓
       final output
```

A supporting builder may therefore produce a single output from multiple generator results.

This preserves the separation between:

* Per-metadata generation.
* Output aggregation.

The engine does not need to understand the internal merging logic.

The worker invokes the supporting builder because the builder belongs to the Dart generation runtime.

## 15. Output Configuration

Output configuration belongs to the generator registration.

Each generator may define:

outputDestination

Defines where generated output should be written.

Example:

```
lib/generated/
```

A destination may also describe an output pattern such as:

```
lib/generated/*.g.dart
```

If no destination is supplied, the default destination is the directory containing the source file that caused the generation.

### outputFileType

Defines the generated file extension/type.

The default is:

```
.g.dart
```

The design intentionally allows other textual output types.

For example:

```
.txt
.json
.md
.sql
```

The engine uses this configuration when planning output files.

The worker does not need to send this configuration back with every generated output because the engine already received the generator configuration during worker initialization.

## 16. Output Flow

The worker returns generated output together with the identity of the generator that produced it.

Conceptually:

```
Worker → Engine
generator: ModelGenerator
output: "class UserModel {...}"
```

The engine already knows the configuration associated with ModelGenerator.

Therefore the worker does not need to repeatedly return:

* Output destination.
* File type.
* Scan paths.
* Other static generator configuration.

The engine combines:

```
Generator identity
        +
Registered configuration
        +
Source metadata
        +
Generated output
```

to determine the final output path and file.

## 17. Output Strategies

dgen supports two conceptual output strategies.

### 1:1

Each generated result becomes an individual output file.

Example:

```
User.dart
    ↓
User.g.dart
Order.dart
    ↓
Order.g.dart
```

### n:1

Multiple generated results are consolidated into a single output.

Example:

```
User.dart
Order.dart
Product.dart
       ↓
   ModelGenerator
       ↓
     Merger
       ↓
models.g.dart
```

The generator does not need to know whether its output will ultimately be written using a 1:1 or n:1 strategy.

The supporting builder is responsible for aggregation when required.

## 18. Output Planning

The output planner runs inside the engine.

It determines:

* Output destination.
* Output filename.
* Output extension.
* Whether multiple outputs belong to the same final file.
* Whether an output is new or replaces an existing generated file.

The planner uses the configuration obtained from the worker during initialization.

Generated output itself remains opaque.

The engine does not need to understand the semantics of the generated text.

## 19. File Writing

The engine owns file creation and modification.

Responsibilities include:

* Create directories.
* Determine final paths.
* Write generated files.
* Format supported output types.
* Track generated files.
* Track generated directories.
* Produce diagnostics.

The worker does not directly write generated files.

This keeps filesystem ownership inside the engine and prevents generators from bypassing the generation lifecycle.

## 20. Generated File Tracking

The engine maintains a record of files and directories created during generation.

This is required for cleanup.

For example:

```
Generation
    ↓
lib/generated/user.g.dart
lib/generated/order.g.dart
lib/generated/models.g.dart
    ↓
Engine records generated paths
```

When the user invokes cleanup, the engine can remove files and directories that it previously generated.

Generated-file tracking is therefore an engine responsibility rather than a generator responsibility.

The exact persistence mechanism for this tracking is implementation-defined.

## 21. Formatting

The engine formats generated Dart files before writing them.

Formatting is considered an implementation detail of the output stage.

Support for additional output formats may be added in the future.

Formatting must not alter the generator contract.

Generators continue to produce strings.

## 22. Error Handling

The default behaviour is fail-fast.

If a generator fails, generation stops immediately.

The worker reports the failure to the engine through the protocol.

The engine is responsible for presenting the failure to the user and determining whether the worker should terminate.

Future versions may allow configurable failure strategies, including:

* Fail immediately.
* Continue generation while reporting failures.
* Skip failed generators.

This behaviour will be configurable.

## 23. Worker Lifecycle

A worker has a clearly defined lifecycle.

```
START
  ↓
Initialize Dart runtime
  ↓
Execute DgenRegistry
  ↓
Send configuration
  ↓
WAIT
  ↓
Receive metadata
  ↓
Execute generators
  ↓
Return generated output
  ↓
WAIT
  ↓
Receive more metadata
  ↓
...
  ↓
Receive completion signal
  ↓
Flush supporting builders
  ↓
Return final generated output
  ↓
SHUTDOWN
```

The registry is initialized once per generation run.

Generators and supporting builders may therefore retain state for the duration of the run.

The engine does not create multiple registry instances for individual metadata objects.

## 24. Communication Responsibilities

The communication boundary should remain intentionally narrow.

```
Engine → Worker
```

The engine may send:

* Generation initialization/control messages.
* Metadata.
* Completion signals.
* Future control messages.

```
Worker → Engine
```

The worker may send:

* Registry configuration.
* Generated output.
* Supporting-builder output.
* Errors.
* Completion status.

The exact JSON payload structures are defined by the dgen protocol and may evolve independently from the implementation architecture.

## 25. Design Principles

### Engine Owns Execution

The engine owns the project-level generation lifecycle.

It discovers the project, starts the worker, parses source code, produces metadata, plans output, writes files, and performs cleanup.

### Worker Owns Dart Execution

The worker owns execution of user-defined Dart generators and supporting builders.

The engine does not execute arbitrary Dart code itself.

### Toolkit Owns Authoring APIs

The toolkit exists to help developers write generators.

It provides the generator runtime required by the worker.

### Parser Independence

The parser is replaceable.

The metadata model is not.

### Opaque Generated Output

Generated output belongs entirely to generators.

The engine transports and writes generated strings without interpreting their contents.

### Strategy Independence

Output strategy is independent from generator implementation.

Generators should never need to know how their output will eventually be written.

### Configuration Is Runtime-Discovered

The engine does not attempt to understand arbitrary Dart registration code.

The Dart worker executes the registration and reports the resulting configuration.

### Minimal Contracts

Every interface inside dgen should expose the smallest contract capable of solving the problem.

Smaller contracts produce simpler implementations and fewer long-term compatibility issues.

### Avoid Unnecessary Generality

dgen should not introduce general-purpose infrastructure unless there is a concrete requirement for it.

For example, the engine/worker protocol uses newline-delimited JSON rather than a general-purpose binary framing system because dgen’s protocol payloads are JSON.

## 26. Deferred Features

The following items are intentionally postponed beyond the MVP.

* Semantic parsing.
* Incremental builds.
* Build graph.
* Persistent cache.
* File watching.
* Parallel generation.
* Advanced diagnostics.
* Cross-generator communication.
* Plugin ecosystem.
* Performance optimizations.
* Protocol payload optimizations.
* Alternative transport/framing mechanisms.

The architecture should remain flexible enough to accommodate these features without requiring breaking API changes.

## 27. Terminology

| Term               | Meaning                                                                                  |
|--------------------|------------------------------------------------------------------------------------------|
| Engine             | Rust implementation responsible for project-level generation orchestration               |
| Toolkit            | Dart package providing APIs and runtime for writing and executing generators             |
| Worker             | Long-running Dart process started by the engine to execute user-defined generation logic |
| Generator          | User-defined logic that transforms metadata into generated textual output                |
| Supporting Builder | Optional user-defined logic that aggregates or transforms generator output               |
| Registry           | User-defined DgenRegistry containing generator registrations and configuration           |
| Metadata           | Stable data model produced by the engine and consumed by generators                      |
| Configuration      | Runtime configuration exposed by the user’s registry to the engine                       |
| Output Destination | Location/pattern where generated output should be written                                |
| Output File Type   | Extension/type of generated output; .g.dart by default                                   |
| Strategy           | Defines how generated results become final output files                                  |
| Parser             | Internal implementation responsible for parsing Dart source                              |
| Protocol           | JSON-based communication format used between engine and worker                           |
| Framing            | Mechanism used to identify individual protocol messages in the stdin/stdout stream       |

## 28. Guiding Philosophy

The design of dgen can be summarized as:

The engine discovers the project and produces metadata, the worker executes user-defined generators, and the engine decides how the resulting output becomes files.

The engine owns orchestration.

The worker owns Dart execution.

The toolkit owns the generator authoring API.

The parser remains an implementation detail.

Generated output remains opaque.

Configuration is resolved by Dart rather than reverse-engineered by the Rust engine.

Everything else should remain as simple as possible until a concrete requirement demands additional complexity.
