# trace

Trace events and JSONL logging: a leaf crate every layer may write to, with no
dependency on any other internal crate.

Owner paths: `crates/trace`.

## Responsibilities

- Define the seven stages a job passes through (`Recv`, `Auth`, `Validate`,
  `Queue`, `Render`, `Submit`, `Result`) and the closed `FieldKey` set allowed
  in event fields.
- Redact at the write entry point, not at call sites: key-name rules, value
  rules and an allow-list, in that fixed order.
- Write one JSONL file per day, rotate on open, gzip finished days, and keep
  `DEFAULT_RETENTION_DAYS` (90) of history.
- Provide the read path used by `logs` and `trace.tail`: `read_events`,
  `events_since`, `earliest_seq`.
- Never block a print: a full channel drops events and increments a dropped
  counter; a write failure warns once and is otherwise ignored.

## Boundaries

- No internal dependencies at all: it is the dependency-graph leaf. It may not
  depend on `store`, `engine` or any platform crate.
- No document content in events. Metadata only: digest, byte counts, stage,
  code, durations. Base64 bodies, document text and tokens are forbidden.
- No network and no upload. Traces stay in the data directory; an export bundle
  is written where the user asks and deleted on its own schedule.

## Source map

| Path | Behaviour |
|---|---|
| `crates/trace/src/event.rs` | `Stage`, `FieldKey`, `TraceEvent`, `Tracer`, `EventBuilder` |
| `crates/trace/src/id.rs` | `TraceId` |
| `crates/trace/src/sink.rs` | `Sink`, `JsonlSink`, `MemorySink`, `NullSink`, `LogLevel`, `RotateOnOpen` |
| `crates/trace/src/read.rs` | `read_events`, `events_since`, `earliest_seq` |

## Invariants

- `seq` is monotonic and unique per data directory; a gap must be explainable by
  the dropped counter. `since` cursors rely on this.
- A redaction rule runs before serialisation, so a forbidden value cannot be
  written even by a caller that passes it.
- Logging never returns an error into a print path. `let _ =` is legitimate
  only here and must carry a comment saying why the loss is acceptable.
- Turning logging off produces no JSONL and no record; `usage-only` writes the
  record without debug events.

## Verification

```sh
cargo test -p printkit-trace --all-features
cargo test -p printkit-trace --no-default-features    # gzip off still reads
bash scripts/gates.sh                                  # gate 11: full event chain
bash tests/scripts/trace_subscribe.sh
```

Gate 11 asserts a single `pdf` run leaves a queryable `recv`–`validate`–
`render`–`result` chain; `trace_subscribe.sh` covers the streaming view.

## Change log

- 2026-11-25: page created. Retention default (90 days) and the stage list read
  from source; the architecture page's older 14-day figure is stale.
