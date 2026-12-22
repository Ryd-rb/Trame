//! SQLite adapter v1: complete ordinary-table projection, explicit integer primary-key order.
use crate::{Failure, Result, Revisions};
use rusqlite::{Connection, OpenFlags, types::ValueRef};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Completeness {
    CompleteTable,
    UnverifiedSubset,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Visibility {
    pub source_identity: String,
    pub schema_revision: String,
    pub tenant: String,
    pub access_policy: String,
    pub session_context: String,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Projection {
    pub table: String,
    pub key: String,
    pub value: String,
    pub completeness: Completeness,
    pub visibility: Visibility,
    pub revisions: Revisions,
    pub max_rows: usize,
}

impl std::fmt::Debug for Projection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Projection(<private>)")
    }
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    #[serde(serialize_with = "serialize_key")]
    pub key: i64,
    pub value: u16,
}

// Preserve all signed SQLite keys using unsigned compact sign/magnitude fields.
fn serialize_key<S: serde::Serializer>(
    key: &i64,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Key {
        negative: bool,
        magnitude: u64,
    }
    Key {
        negative: *key < 0,
        magnitude: key.unsigned_abs(),
    }
    .serialize(serializer)
}

pub type SchemaEntry = (String, String, String, Option<String>);

/// Sensitive evidence view. No Debug payload or implicit Serialize implementation.
/// The integration layer must keep this in its protected store, never in public manifests.
pub struct PrivateRecord<'a> {
    pub canonical_path: &'a Path,
    pub projection: &'a Projection,
    pub schema: &'a [SchemaEntry],
    pub query: &'a str,
    pub sqlite_source_id: &'a str,
    pub conversion: &'static str,
    pub parameters: &'a [u16],
    pub rows: &'a [Row],
    pub compact_bytes: &'a [u8],
    pub snapshot_identity: &'a [u8; 32],
}

impl std::fmt::Debug for PrivateRecord<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PrivateRecord(<private>)")
    }
}

const CONVERSION: &str = "INTEGER->u16-exact/nonnullable/key-ascending-binary";

/// Immutable materialization is both the analyzed and consumed input. Never reopen the DB to consume.
pub struct Capture {
    path: PathBuf,
    projection: Projection,
    rows: Vec<Row>,
    identity: [u8; 32],
    compact_bytes: Vec<u8>,
    schema: Vec<SchemaEntry>,
    query: String,
    sqlite_source_id: String,
}

impl std::fmt::Debug for Capture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Capture(<private>)")
    }
}

impl Capture {
    pub fn private_record(&self) -> PrivateRecord<'_> {
        PrivateRecord {
            canonical_path: &self.path,
            projection: &self.projection,
            schema: &self.schema,
            query: &self.query,
            sqlite_source_id: &self.sqlite_source_id,
            conversion: CONVERSION,
            parameters: &[],
            rows: &self.rows,
            compact_bytes: &self.compact_bytes,
            snapshot_identity: &self.identity,
        }
    }
    /// Sensitive access: caller must remain in the protected analysis/consumption boundary.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// A comparison only. Success never authorizes a later read of mutable database data.
    /// Consumption continues to use `rows()` even when a writer changes the database afterwards.
    pub fn check_current(&self, path: &Path, projection: &Projection) -> Result<()> {
        let fresh = capture(path, projection)?;
        if self.path != fresh.path || self.identity != fresh.identity {
            return Err(Failure::Stale);
        }
        Ok(())
    }

    pub fn projection(&self) -> &Projection {
        &self.projection
    }
}

fn sql_ident(s: &str) -> Result<String> {
    if s.is_empty()
        || s.len() > 64
        || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || s.as_bytes()[0].is_ascii_digit()
    {
        return Err(Failure::Unsupported);
    }
    Ok(format!("\"{s}\""))
}

fn checked_path(path: &Path) -> Result<PathBuf> {
    // Refuse links at every path component; no URI parameters or implicit database creation.
    let absolute = std::path::absolute(path).map_err(|_| Failure::Storage)?;
    let mut prefix = PathBuf::new();
    for c in absolute.components() {
        prefix.push(c);
        let m = std::fs::symlink_metadata(&prefix).map_err(|_| Failure::Storage)?;
        if m.file_type().is_symlink() {
            return Err(Failure::Unsupported);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if m.file_attributes() & 0x400 != 0 {
                return Err(Failure::Unsupported);
            }
        }
    }
    if !absolute.is_file() {
        return Err(Failure::Storage);
    }
    absolute.canonicalize().map_err(|_| Failure::Storage)
}

pub fn capture(path: &Path, projection: &Projection) -> Result<Capture> {
    capture_inner(path, projection, || {})
}

fn capture_inner(path: &Path, p: &Projection, after_snapshot: impl FnOnce()) -> Result<Capture> {
    p.revisions.validate()?;
    if p.completeness != Completeness::CompleteTable {
        return Err(Failure::Incomplete);
    }
    if p.max_rows == 0 || p.max_rows > 1_000_000 {
        return Err(Failure::Limit);
    }
    let v = &p.visibility;
    if [
        &v.source_identity,
        &v.schema_revision,
        &v.tenant,
        &v.access_policy,
        &v.session_context,
    ]
    .iter()
    .any(|x| x.is_empty() || x.len() > 256)
    {
        return Err(Failure::Unauthorized);
    }
    let table = sql_ident(&p.table)?;
    let key = sql_ident(&p.key)?;
    let value = sql_ident(&p.value)?;
    if p.key.eq_ignore_ascii_case(&p.value) {
        return Err(Failure::Unsupported);
    }
    let path = checked_path(path)?;
    let mut conn = Connection::open_with_flags(
        &path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|_| Failure::Storage)?;
    conn.busy_timeout(std::time::Duration::from_secs(2))
        .map_err(|_| Failure::Storage)?;
    conn.execute_batch("PRAGMA query_only=ON; PRAGMA trusted_schema=OFF;")
        .map_err(|_| Failure::Query)?;
    let tx = conn.transaction().map_err(|_| Failure::Query)?;
    // The first read fixes the snapshot. Schema, type model, and every row use this same transaction.
    let schema: Vec<SchemaEntry> = tx
        .prepare("SELECT type,name,tbl_name,sql FROM sqlite_schema ORDER BY type,name,tbl_name LIMIT 4097")
        .map_err(|_| Failure::Query)?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .map_err(|_| Failure::Query)?
        .collect::<std::result::Result<_, _>>()
        .map_err(|_| Failure::Query)?;
    if schema.len() > 4096
        || schema
            .iter()
            .map(|(kind, name, table, sql)| {
                kind.len() + name.len() + table.len() + sql.as_ref().map_or(0, String::len)
            })
            .sum::<usize>()
            > 1_048_576
    {
        return Err(Failure::Limit);
    }
    after_snapshot();
    let sqlite_source_id: String = tx
        .query_row("SELECT sqlite_source_id()", [], |r| r.get(0))
        .map_err(|_| Failure::Query)?;
    let (kind, without_rowid): (String, i64) = tx
        .query_row(
            "SELECT type,wr FROM pragma_table_list WHERE schema='main' AND name=?1",
            [&p.table],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| Failure::Query)?;
    if kind != "table" || without_rowid != 0 {
        return Err(Failure::Unsupported);
    }
    let columns: Vec<(String, String, i64, i64)> = tx
        .prepare(&format!("PRAGMA main.table_xinfo({table})"))
        .map_err(|_| Failure::Query)?
        .query_map([], |r| Ok((r.get(1)?, r.get(2)?, r.get(5)?, r.get(6)?)))
        .map_err(|_| Failure::Query)?
        .collect::<std::result::Result<_, _>>()
        .map_err(|_| Failure::Query)?;
    if columns.iter().filter(|c| c.2 != 0).count() != 1
        || !columns
            .iter()
            .any(|c| c.0 == p.key && c.1.eq_ignore_ascii_case("INTEGER") && c.2 == 1 && c.3 == 0)
        || !columns.iter().any(|c| c.0 == p.value && c.3 == 0)
    {
        return Err(Failure::Unsupported);
    }
    let query = format!("SELECT {key},{value} FROM main.{table} ORDER BY {key} ASC");
    let mut stmt = tx.prepare(&query).map_err(|_| Failure::Query)?;
    let mut cursor = stmt.query([]).map_err(|_| Failure::Query)?;
    let mut rows = Vec::new();
    while let Some(row) = cursor.next().map_err(|_| Failure::Query)? {
        if rows.len() == p.max_rows {
            return Err(Failure::Limit);
        }
        let k = match row.get_ref(0).map_err(|_| Failure::Query)? {
            ValueRef::Integer(k) => k,
            _ => return Err(Failure::LossyConversion),
        };
        let value = match row.get_ref(1).map_err(|_| Failure::Query)? {
            ValueRef::Null => return Err(Failure::Null),
            ValueRef::Integer(n) => u16::try_from(n).map_err(|_| Failure::LossyConversion)?,
            _ => return Err(Failure::LossyConversion),
        };
        if rows.last().is_some_and(|r: &Row| r.key >= k) {
            return Err(Failure::Incomplete);
        }
        rows.push(Row { key: k, value });
    }
    if rows.is_empty() {
        return Err(Failure::Empty);
    }
    drop(cursor);
    drop(stmt);
    #[derive(Serialize)]
    struct Record<'a> {
        format: &'static str,
        path: &'a Path,
        projection: &'a Projection,
        schema: &'a [SchemaEntry],
        query: &'a str,
        conversion: &'static str,
        sqlite_source_id: &'a str,
        rows: &'a [Row],
    }
    let compact_bytes = crate::compact_bytes(&Record {
        format: "trame.sqlite-capture/1",
        path: &path,
        projection: p,
        schema: &schema,
        query: &query,
        conversion: CONVERSION,
        sqlite_source_id: &sqlite_source_id,
        rows: &rows,
    })?;
    let identity = Sha256::digest(&compact_bytes).into();
    tx.commit().map_err(|_| Failure::Query)?;
    Ok(Capture {
        path,
        projection: p.clone(),
        rows,
        identity,
        compact_bytes,
        schema,
        query,
        sqlite_source_id,
    })
}

#[cfg(test)]
mod snapshot_test {
    use super::*;
    #[test]
    fn writer_after_snapshot_cannot_change_materialized_rows() {
        let (_dir, path, p) = crate::database_test_support::fixture(&[0, 1024, 1024, 2048]);
        let writer = Connection::open(&path).unwrap();
        writer.execute_batch("PRAGMA journal_mode=WAL").unwrap();
        let cap = capture_inner(&path, &p, || {
            writer
                .execute("INSERT INTO inputs VALUES(9,2049)", [])
                .unwrap();
        })
        .unwrap();
        assert_eq!(
            cap.rows().iter().map(|r| r.value).collect::<Vec<_>>(),
            [0, 1024, 1024, 2048]
        );
        assert_eq!(cap.check_current(&path, &p), Err(Failure::Stale));
    }
}
