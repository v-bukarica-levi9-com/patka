# An agent-agnostic core with one LLM adapter

## Context

A user describes an algorithm in words, and an agent proposes a graph and a contract. Which LLM provider the client will
use is not decided. LLM output is not reproducible.

## Decision

The core exposes `propose`, `diff`, `accept` and `validate` so any agent, including the Software Factory's, can drive
them. A built-in `propose` calls an LLM through one adapter in the `agent` crate, with output constrained to a schema.
It returns a graph, a separate draft contract and a list of assumptions and ambiguities. The adapter uses a 60 s
timeout, at most 3 attempts with 1 s and then 2 s backoff on HTTP 429 and 5xx, and no retry on other 4xx. Replies can be
recorded and replayed, and all tests replay recorded replies. Graph and contract changes are shown separately, and a
contract change needs an explicit `accept`. The API key comes only from the environment or the OS keychain and is never
logged. With no provider and no replay, the command reports `LLM_NOT_CONFIGURED`.

## Consequences

- Tests are deterministic and need no network.
- Swapping the provider touches one adapter.
- Which provider and model, and the account, are still open.

## Alternatives

- No built-in LLM call: an outside agent writes the files and the tool only validates and diffs.
- A built-in LLM call only, with no agent-agnostic commands.
