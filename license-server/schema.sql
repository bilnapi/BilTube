CREATE TABLE IF NOT EXISTS entitlements (
  machine_hash TEXT PRIMARY KEY,
  trial_start INTEGER NOT NULL CHECK (trial_start > 0),
  blocked INTEGER NOT NULL DEFAULT 0 CHECK (blocked IN (0,1))
);
