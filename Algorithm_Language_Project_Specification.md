# Project Specification — Algorithm Language and Native Compilation

**Version** 0.1 · **Date** December 21, 2026 · **Status** Initial proposal for the existing Software Factory

## 1. Project Objective

Develop a new language and toolchain that let users design algorithms through prompts to an AI agent, view their block diagrams, connect functions and obtain optimized native executable code. A set of checks is generated for each algorithm, with an automatically evaluated Source of Evidence.

The existing Software Factory manages development of this project. Building the platform is outside the project scope.

### Expected Deliverables

- A versioned language schema and semantics.
- An AI interface for proposing algorithms and their connections.
- Visual diagrams and validated diagram edits.
- A compiler that generates native artifacts from the model.
- A check generator, execution capability and evidence report.
- A CLI and machine-readable outputs for integration with the existing Software Factory.

### Initial Scope

The first version includes i64 and bool, basic arithmetic, comparisons, branching, loops and function calls. Recursion, dynamic memory, pointers, networking, I/O and floating-point arithmetic are outside the first version. macOS ARM64 is the proposed target platform. Confirm the target before choosing a distribution approach.

## 2. Usage Flow

~~~mermaid
flowchart TD
    A["Prompt and requirement"] --> B["AI graph proposal"]
    B --> C["Validation and diagram"]
    C --> D["Accepted model"]
    D --> E["Native compiler"]
    E --> F["Executable artifact"]
    A --> G["Accepted contract"]
    D --> H["Coverage targets"]
    G --> I["Check generator"]
    H --> I
    I --> J["Execution and comparison"]
    F --> J
    J --> K["Source of Evidence"]
~~~

The agent proposes a model and draft contract. The user reviews the diagram, assumptions and changes. The validated model is compiled, and checks run against the specific artifact. The result is returned to the existing Software Factory.

### Example Prompt

~~~text
Create a sumTo function that adds the integers from 1 to n.
The contract domain is 0 ≤ n ≤ 1,000,000.
Connect the result to the minimum function in boundedSum(n, limit).
Show the branches, loop and value transfers.
Propose a separate contract with a mathematical formula for the sum.
~~~

The agent returns a proposed graph, a draft contract and a list of assumptions. When modifying an existing algorithm, it also returns the IDs of changed elements. The validator checks the proposal before compilation. Changes to an accepted contract undergo a separate review.

## 3. Language Model

The proposed authoritative representation is a versioned typed graph in JSON. The visualization uses the same identifiers. Changes made through the agent or editor become proposed edits to this model.

| Element | Semantics |
|---|---|
| Function | Name, typed parameters, return type and entry block |
| Block | Ordered operations and a terminator |
| Operation | Typed inputs, output and identifier |
| Data edge | Reference to a previously defined value |
| Control edge | Transfer to a block with arguments |
| Branch | Boolean condition and two labeled outgoing edges |
| Loop | Back edge carrying values for the next iteration |
| Call | Function name, typed arguments and result |

Blocks accept parameters. On a control transfer, arguments are bound simultaneously to the target block's parameters. A value must be available on every path to its use. Calls are direct and their signatures are checked. Cyclic calls are rejected in the first version.

### Execution Semantics

- i64 is a signed 64-bit integer. Overflow in addition, subtraction, multiplication or negation produces ArithmeticOverflow.
- Division truncates toward zero. A zero divisor produces DivisionByZero. Dividing the minimum i64 by -1, or taking the corresponding remainder, produces ArithmeticOverflow.
- Operations execute in block order. Only the selected branch executes. Logical short-circuiting is represented through control flow.
- Errors propagate from a callee to its caller. Optimization preserves the value and observable error status.
- Loops may be unbounded. Checks run in an isolated process with time and memory limits. A timeout yields UNKNOWN.

## 4. Example Graph

sumTo adds the integers from 1 to n. The contract for the first example uses the domain 0 to 1,000,000. The example graph also includes minimum and boundedSum.

~~~mermaid
flowchart TD
    A["entry: i = 0, s = 0"] --> B["loop: i, s"]
    B --> C{"i < n"}
    C -->|yes| D["body: i + 1, s + i + 1"]
    D -->|"new i, new s"| B
    C -->|no| E["exit: return s"]
~~~

The body first computes the new i, then adds it to s. The following JSON illustrates the proposed format. References prefixed with % identify values, and i64 constants use decimal strings.

~~~json
{
  "schemaVersion": "0.1",
  "functions": [
    {
      "id": "sumTo",
      "params": [
        {
          "id": "%n",
          "type": "i64"
        }
      ],
      "result": "i64",
      "entry": "entry",
      "blocks": [
        {
          "id": "entry",
          "params": [],
          "ops": [],
          "term": {
            "op": "br",
            "target": "loop",
            "args": [
              {
                "i64": "0"
              },
              {
                "i64": "0"
              }
            ]
          }
        },
        {
          "id": "loop",
          "params": [
            {
              "id": "%i",
              "type": "i64"
            },
            {
              "id": "%s",
              "type": "i64"
            }
          ],
          "ops": [
            {
              "id": "%more",
              "type": "bool",
              "op": "lt",
              "args": [
                "%i",
                "%n"
              ]
            }
          ],
          "term": {
            "op": "condbr",
            "condition": "%more",
            "then": {
              "target": "body",
              "args": []
            },
            "else": {
              "target": "exit",
              "args": []
            }
          }
        },
        {
          "id": "body",
          "params": [],
          "ops": [
            {
              "id": "%nextI",
              "type": "i64",
              "op": "add",
              "args": [
                "%i",
                {
                  "i64": "1"
                }
              ]
            },
            {
              "id": "%nextS",
              "type": "i64",
              "op": "add",
              "args": [
                "%s",
                "%nextI"
              ]
            }
          ],
          "term": {
            "op": "br",
            "target": "loop",
            "args": [
              "%nextI",
              "%nextS"
            ]
          }
        },
        {
          "id": "exit",
          "params": [],
          "ops": [],
          "term": {
            "op": "ret",
            "value": "%s"
          }
        }
      ]
    },
    {
      "id": "minimum",
      "params": [
        {
          "id": "%a",
          "type": "i64"
        },
        {
          "id": "%b",
          "type": "i64"
        }
      ],
      "result": "i64",
      "entry": "entry",
      "blocks": [
        {
          "id": "entry",
          "params": [],
          "ops": [
            {
              "id": "%less",
              "type": "bool",
              "op": "lt",
              "args": [
                "%a",
                "%b"
              ]
            }
          ],
          "term": {
            "op": "condbr",
            "condition": "%less",
            "then": {
              "target": "a",
              "args": []
            },
            "else": {
              "target": "b",
              "args": []
            }
          }
        },
        {
          "id": "a",
          "params": [],
          "ops": [],
          "term": {
            "op": "ret",
            "value": "%a"
          }
        },
        {
          "id": "b",
          "params": [],
          "ops": [],
          "term": {
            "op": "ret",
            "value": "%b"
          }
        }
      ]
    },
    {
      "id": "boundedSum",
      "params": [
        {
          "id": "%n",
          "type": "i64"
        },
        {
          "id": "%limit",
          "type": "i64"
        }
      ],
      "result": "i64",
      "entry": "entry",
      "blocks": [
        {
          "id": "entry",
          "params": [],
          "ops": [
            {
              "id": "%sum",
              "type": "i64",
              "op": "call",
              "callee": "sumTo",
              "args": [
                "%n"
              ]
            },
            {
              "id": "%bounded",
              "type": "i64",
              "op": "call",
              "callee": "minimum",
              "args": [
                "%sum",
                "%limit"
              ]
            }
          ],
          "term": {
            "op": "ret",
            "value": "%bounded"
          }
        }
      ]
    }
  ]
}
~~~

boundedSum calls sumTo, then calls minimum with the sum and limit. The diagram shows the calls and value transfers. If sumTo reports an error, minimum is skipped.

~~~mermaid
flowchart TD
    A["boundedSum(n, limit)"] --> B["sumTo(n)"]
    B -->|"sum"| C["minimum(sum, limit)"]
    A -->|"limit"| C
    C --> D["Result"]
~~~

Calls are represented as operations with a function identifier and typed arguments. In this version, connections between functions transfer values through calls. The visual editor or agent proposes graph changes, and the validator checks signatures and dependency order.

## 5. Functional Requirements

| ID | Priority | Requirement | Acceptance criterion |
|---|---|---|---|
| REQ-01 | P0 | The agent receives an algorithm description and proposes a versioned graph and a draft behavior contract. | For sumTo, the agent produces a valid graph, a visualization and a separate contract draft. Ambiguities are identified. |
| REQ-02 | P0 | The system displays operations, control flow, typed data connections and function calls. | Branching and loop views show labeled edges linked to graph element IDs. |
| REQ-03 | P0 | Functions have typed inputs and an output. The agent and user edits can connect one function's result to another's argument. | boundedSum calls sumTo and minimum. A connection with an incompatible type is rejected with its location. |
| REQ-04 | P0 | The language supports i64, bool, constants, +, -, *, /, %, comparisons and logical branching. | Boundary cases, division by zero and overflow produce defined results or statuses. |
| REQ-05 | P0 | The language supports conditional branches, unconditional jumps, loops and function returns. | sumTo and minimum produce the expected results. An unexecuted branch does not raise an error. |
| REQ-06 | P0 | The validator checks the schema, types, identifiers, value availability and arguments for every branch and call. | An invalid graph produces a diagnostic code and element ID. Compilation stops. |
| REQ-07 | P0 | The compiler translates a valid graph into object code and an executable artifact for the selected platform. | The generated program runs on the target platform and returns a value or a defined error. |
| REQ-08 | P0 | The compiler offers unoptimized and optimized modes that preserve observable behavior. | Both modes produce the same value or status on the reference corpus, including errors. |
| REQ-09 | P0 | Each algorithm can have a versioned contract with a domain, expectations and properties. | The sumTo contract expresses n(n+1)/2 over the defined domain without invoking the implementation. |
| REQ-10 | P0 | Inputs, expectations, boundary cases and branch coverage targets are generated from the contract and graph structure. | The generator produces a reproducible set with a seed and links to the contract and graph elements. |
| REQ-11 | P0 | Checks run the native artifact and compare its output with independent expectations. A reference interpreter checks translation semantics. | An intentionally changed operation produces FAIL with the input, expected result and actual result. |
| REQ-12 | P0 | The system stores a manifest, reports and provenance for the graph source, contracts, tests and binary artifact. | The report identifies exact versions and hashes and enables a failed check to be reproduced. |
| REQ-13 | P0 | The system provides a machine-readable result for each mandatory check and for the overall run. | FAIL, UNKNOWN or NOT_RUN on a mandatory check prevents an overall PASS. |
| REQ-14 | P0 | Proposed graph and contract changes are shown separately. The tool exposes a CLI and JSON output for the existing Software Factory. | Contract changes require explicit acceptance. The CLI returns status and artifact paths. |
| REQ-15 | P0 | The system measures execution time, compilation time and artifact size on a reference corpus. | The report lists the platform, configuration, repetition count and comparison with reference code. |
| REQ-16 | P1 | For supported properties, the system can attach the result of an SMT or other formal check. | The report states the model, assumptions, bounds, tool and outcome, including UNKNOWN. |
| REQ-17 | P1 | Consider a textual DSL and parser generator as an additional representation of the graph. | If introduced, text–graph–text conversion preserves the semantic model. |

P0 denotes the first usable version. P1 denotes a subsequent iteration.

## 6. Compilation

The proposed flow is a validated graph, backend intermediate representation, optimization, object code and linking. The result runs on the target platform. A small host program can be generated to call exported functions during testing.

The export interface must define argument types, the return value and the arithmetic error status. A C ABI with an output parameter and status is proposed. The precise ABI will be part of the versioned specification.

LLVM is the initial candidate. Cranelift will be evaluated on the same corpus. Selection will be based on measurements of compilation time, execution time and integration complexity.

### Performance

Measure arithmetic expressions, branches, loops and function composition against equivalent hand-written C with the same error semantics. Record hardware, tool versions, optimization mode and repetition count. Set acceptance thresholds based on initial measurements. No specific speedup is promised at this stage.

### Other Nonfunctional Requirements

| ID | Requirement | Check |
|---|---|---|
| NFR-01 | Reproducibility | The same graph, contract, seed and configuration produce the same test inputs and results. |
| NFR-02 | Isolation | Untrusted graph processing and test execution run with time and memory limits. |
| NFR-03 | Traceability | Diagnostics and counterexamples link to the graph version and element ID when available. |
| NFR-04 | Versioning | The schema, semantics and ABI are versioned. Unsupported versions are rejected before compilation. |

## 7. Source of Evidence

### Contract and Check Generation

The contract describes intended behavior independently of the implementation. It includes the signature, input domain, expected values or properties, expected errors and version. The agent proposes a contract, and the responsible reviewer accepts changes.

The generator uses the contract for expectations and the graph structure to select inputs that cover branches, loops, calls and errors. It records uncovered paths. If a path cannot be found, the report states the reason and search bounds.

For sumTo, the contract specifies n × (n + 1) / 2. The reference formula is evaluated using arbitrary-precision integers.

| Input n | Expected |
|---:|---:|
| 0 | 0 |
| 1 | 1 |
| 3 | 6 |
| 1,000,000 | 500,000,500,000 |

### Example Contract Structure

The proposed machine-readable contract uses restricted mathematical expressions over arbitrary-precision integers. exactDiv requires exact integer division. The schema syntax is part of WP-04.

~~~json
{
  "schemaVersion": "0.1",
  "id": "SUM-001",
  "function": "sumTo",
  "inputs": {
    "n": {
      "type": "i64",
      "min": "0",
      "max": "1000000"
    }
  },
  "expect": {
    "status": "OK",
    "value": {
      "op": "exactDiv",
      "args": [
        {
          "op": "mul",
          "args": [
            {
              "var": "n"
            },
            {
              "op": "add",
              "args": [
                {
                  "var": "n"
                },
                {
                  "int": "1"
                }
              ]
            }
          ]
        },
        {
          "int": "2"
        }
      ]
    }
  },
  "expressionSemantics": "unbounded-integer"
}
~~~

### Verification Levels

| Check | Conclusion |
|---|---|
| Static validation | The graph satisfies language rules |
| Examples and generated tests | The tested cases produce the expected result |
| Differential tests | The reference interpreter and native code agree on tested inputs |
| Exhaustive verification | All cases in the stated finite domain have been checked |
| Formal validation | The property has been checked within the stated model and tool bounds |

Passing generated tests does not prove correctness for all inputs. An automated PASS applies to the declared scope of the check. A formal claim requires a separate result with assumptions and bounds.

### Evidence Package

The manifest links hashes of the graph source, contract, tests and binary artifact. It contains tool versions, target, optimization settings, seed, case count, coverage, results, logs and a reproduction command. A counterexample records the actual and expected results.

| Status | Meaning |
|---|---|
| PASS | The mandatory check passed within the stated scope |
| FAIL | A mismatch or invalid result was found |
| UNKNOWN | The check could not reach a conclusion |
| NOT_RUN | The check was not executed |

An overall PASS requires every mandatory check to pass. A change to the graph, contract or artifact requires a new check.

Mandatory checks are specified in advance in the configuration. A missing report or an empty test set for a mandatory property yields UNKNOWN. If the generator cannot find an input for a path, the report records the search bound. A missing expected value prevents a PASS for that check.

A proof covering all inputs requires a formal property and a proof over an explicit model. In the first version, an automated PASS confirms the checks executed within the reported scope. A formal proof receives a separate status with assumptions and bounds.

## 7a. Reference Acceptance Scenarios

| ID | Scenario | Expected result |
|---|---|---|
| AC-01 | A prompt describes sumTo for n from 0 to 1,000,000. | A graph, diagram and separate draft contract are produced. |
| AC-02 | Call sumTo with 3 and 0 in both compilation modes. | Results are 6 and 0 in both modes. |
| AC-03 | boundedSum(3, 4) calls sumTo and minimum. | The result is 4 and the diagram shows the value transfer. |
| AC-04 | An incorrect operand is used in sumTo. | FAIL with a counterexample against the independent formula. |
| AC-05 | A branch argument has the wrong type. | A diagnostic includes the block ID and compilation stops. |
| AC-06 | Division by zero is executed. | DivisionByZero. |
| AC-07 | A mandatory check times out or is not run. | The aggregate result is not PASS. |
| AC-08 | The graph or binary artifact changes after verification. | The previous evidence package is invalid for the new version. |

Arithmetic error tests should include i64 boundaries and the minimum value divided by -1. Branch tests should include an expression that would fail only in the unselected branch.

## 8. Development Work Packages

| Package | Dependencies | Deliverable |
|---|---|---|
| WP-01 — Semantics and schema | Initial package | Versioned graph schema, type rules and error semantics. |
| WP-02 — Validator and visualization | WP-01 | Validator, visualization and typed function connections. |
| WP-03 — Native compiler | WP-01 | First native artifact supporting arithmetic, branches, loops and calls. |
| WP-04 — Contracts and test generator | WP-01 | Contract schema, case generator and coverage targets. |
| WP-05 — Verification and evidence | WP-03, WP-04 | Reference interpreter, execution, manifest and aggregate status. |
| WP-06 — AI integration and CLI | WP-02, WP-05 | Prompt-to-graph and contract workflow, change review and JSON interface. |
| WP-07 — Performance | WP-03 | Reference corpus and measurement report. |
| WP-08 — Tool research | WP-01 | Experiments with LLVM and Cranelift, a visual editor and parsers. |
| WP-09 — Formal validation | WP-04, WP-05 | A Z3 or Alive2 experiment with documented bounds. |

## 9. Research on Free Tools

| Tool | Role and experiment |
|---|---|
| [LLVM](https://llvm.org/docs/tutorial/) | Native backend candidate. Check IR, optimization, object code and error statuses. |
| [Cranelift](https://cranelift.dev/) | Alternative native backend. Compare compilation and execution time on the same corpus. |
| [Langium](https://langium.org/playground/) | Textual frontend in TypeScript. Assess the need for a textual DSL and its integration. |
| [ANTLR](https://lab.antlr.org/) | Parser generator. Evaluate the grammar if a textual DSL is introduced. |
| [Peggy](https://peggyjs.org/online.html) | PEG parser in the browser. Run a quick experiment with a textual grammar. |
| [Blockly](https://docs.blockly.com/) | Visual editor. Evaluate mapping blocks to the typed graph. |
| [Hypothesis](https://hypothesis.readthedocs.io/en/latest/) | Test input generation. Evaluate boundary-case generation and counterexample shrinking. |
| [Z3](https://github.com/Z3Prover/z3) | SMT solver. Evaluate properties on a bounded model and the cost of solving them. |
| [Alive2](https://github.com/AliveToolkit/alive2) | LLVM transformation validation. Check compatibility, supported transformations and bounds. |

LLVM and Cranelift are native backend candidates. ANTLR, Peggy and Langium become relevant if a textual DSL is introduced. Blockly will be evaluated for visual editing. Public playgrounds can be used for experiments with nonconfidential examples. Check interactive availability and terms of use during the research.

## 10. Integration with the Existing Software Factory

The proposed interface covers validation, graph rendering, compilation, test generation, verification and manifest reading. Each command returns a machine-readable status and artifact locations. Command names and event formats should be aligned with the existing system.

~~~text
validate graph.json
render graph.json
compile graph.json --target <target> --opt <level>
generate-tests graph.json contract.json --seed 42
verify <artifact> <test-set>
evidence <manifest>
~~~

## 11. Open Decisions

- Target OS and processor architecture. macOS ARM64 is proposed for the first prototype.
- Backend selection after measuring LLVM and Cranelift.
- Performance thresholds and the reference corpus.
- Integration format for the existing Software Factory.
- Whether a textual DSL is needed in the first release.
- Which checks require formal proof and over which domain.

## 12. First Release Completion Criterion

The user submits a prompt for sumTo and boundedSum. The system proposes graphs and contracts, displays connections, validates the model and generates a native artifact. The generator produces reproducible checks. An intentionally changed operation is detected as FAIL with a counterexample. The correct version produces an evidence package with PASS for all mandatory checks.

The compiler, editor and generators are deliverables of the project. This specification describes requirements and proposals. No claim is made that the prototypes have already been implemented.
