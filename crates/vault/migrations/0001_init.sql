CREATE TABLE tenants (
    id   INTEGER PRIMARY KEY,
    name TEXT NOT NULL COLLATE NOCASE UNIQUE
);
CREATE TABLE subjects (
    id        INTEGER PRIMARY KEY,
    tenant_id INTEGER NOT NULL REFERENCES tenants(id),
    full_name TEXT NOT NULL
);
CREATE TABLE subject_emails (
    subject_id INTEGER NOT NULL REFERENCES subjects(id),
    email      TEXT NOT NULL
);
