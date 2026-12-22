use crate::{Artifact, Revisions, arguments, database::*};
use rusqlite::Connection;
use std::path::PathBuf;

pub fn artifact() -> Artifact {
    Artifact {
        name: "synthetic".into(),
        bytes: 1,
        sha256: "1".repeat(64),
    }
}
pub fn revisions() -> Revisions {
    Revisions {
        contract: artifact(),
        program: artifact(),
        model: artifact(),
        parser: arguments::parser_artifact(),
        launcher: artifact(),
        policy: artifact(),
        lowering: artifact(),
    }
}
pub fn fixture(values: &[i64]) -> (tempfile::TempDir, PathBuf, Projection) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic.sqlite");
    let conn = Connection::open(&path).unwrap();
    conn.execute_batch("CREATE TABLE inputs(id INTEGER PRIMARY KEY, value)")
        .unwrap();
    for (i, v) in values.iter().enumerate() {
        conn.execute("INSERT INTO inputs VALUES(?1,?2)", (i as i64, v))
            .unwrap();
    }
    let p = Projection {
        table: "inputs".into(),
        key: "id".into(),
        value: "value".into(),
        completeness: Completeness::CompleteTable,
        visibility: Visibility {
            source_identity: "synthetic-only".into(),
            schema_revision: "1".into(),
            tenant: "test".into(),
            access_policy: "test-read".into(),
            session_context: "test-session".into(),
        },
        revisions: revisions(),
        max_rows: 1000,
    };
    (dir, path, p)
}
