# store

SQLite persistence: settings, authorised origins and tokens, and the print
record used by statistics and `doctor`.

Owner paths: `crates/store`, `crates/store/migrations`.

## Responsibilities

- Open and migrate `<data-dir>/printkit.db` with `PRAGMA user_version`, applying
  migrations V1–V11 in order inside a transaction each.
- Persist settings as key/value rows (the origin allow-list is `origins`).
- Persist authorisations: tokens are stored as SHA-256 hashes, never plaintext,
  with a revocation flag.
- Write one `print_record` per submitted job and answer record queries,
  statistics buckets, summaries, CSV export and retention cleanup.
- Serve `doctor` with row count and oldest timestamp without a running service.

## Boundaries

- Must not depend on `crates/trace`. Records are a database path; logs are a
  JSONL path, written independently (architecture forbidden edge 6).
- No schema knowledge of documents or protocol types: the store's own structs
  are storage shapes, mapped to wire shapes by the service.
- No HTTP, no rendering, no platform code.

## Source map

| Path | Behaviour |
|---|---|
| `crates/store/src/lib.rs` | `database_path`, `Store`, `open`, `open_existing`, settings, auth, records, stats |
| `crates/store/migrations/V1__init.sql` | Settings and auth tables |
| `crates/store/migrations/V2__print_record.sql` | The print record |
| `crates/store/migrations/V5__token_revocation.sql` | Revocation column |
| `crates/store/migrations/V10__print_record_indexes.sql` | Query indexes |
| `crates/store/migrations/V11__print_record_origin_status_id.sql` | Per-origin scoping columns |

## Invariants

- A database written by a newer build is refused (`SchemaTooNew`) instead of
  being silently downgraded.
- Read-only consumers (`logs`, `stats`, `doctor`) open with a busy timeout and
  never write; WAL side files are recovered before a read-only open so a
  crashed writer does not break a query.
- A database with `user_version = 0` is unmigrated: `read_settings` returns an
  empty map instead of querying the missing `setting` table, so a concurrent
  `serve` start reaches lock arbitration instead of failing with `E_CONFIG`.
- `<data_dir>/printkit.db` is produced by `database_path`; no other module
  joins `DB_FILE` itself.
- Token comparison is constant-time and against the hash; a plaintext token
  never reaches disk.
- Statistics and cleanup are bounded: retention removes old rows in a
  documented window, and a summary never loads the whole table.

## Verification

```sh
cargo test -p printkit-store
bash tests/scripts/records_client.sh
bash tests/scripts/age_records.sh
```

Gate 17 runs the records and retention e2e against a built binary; the migration
test asserts the recorded `user_version` after each applied migration.

## Change log

- 2026-11-30: `database_path` became the only database-path join; read-only
  commands keep using `open_existing`.
- 2026-11-30: `read_settings` returns no settings for an unmigrated database;
  a second `serve` racing the first migration now fails with
  `E_ALREADY_RUNNING`, not `E_CONFIG`.
- 2026-11-25: page created. Migration list and the token-hash rule recorded
  from the current schema.
