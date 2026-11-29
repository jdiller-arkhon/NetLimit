# Expand / contract (zero-downtime)
Rename column `name` → `full_name`:
1. **Expand**: add `full_name` nullable. Deploy code that writes both, reads old.
2. **Backfill** in batches (`UPDATE … WHERE id BETWEEN …`), not one giant transaction.
3. Switch reads to `full_name`. Deploy.
4. Add NOT NULL (via `CHECK … NOT VALID` then `VALIDATE CONSTRAINT` on big tables).
5. **Contract**: stop writing `name`; later drop it.

Rules: each step deployable & rollback-safe; old and new app versions run concurrently during deploy.
Index: `CREATE INDEX CONCURRENTLY` (cannot run inside a transaction block — configure ORM migration accordingly).
Set `lock_timeout` (e.g. `SET lock_timeout = '5s'`) in migrations to avoid queueing behind long locks.
