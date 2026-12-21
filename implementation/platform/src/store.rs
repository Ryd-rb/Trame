use crate::{Artifact, Error, Mode, Result, Role, Snapshot, access::valid_id};
use hmac::{Hmac, Mac};
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use sha2::Sha256;
use std::{
    fs::OpenOptions,
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};
use zeroize::Zeroizing;

const INIT: &str = "
CREATE TABLE owner (id INTEGER PRIMARY KEY CHECK(id=1), proof BLOB NOT NULL) STRICT;
CREATE TABLE runs (
 run TEXT PRIMARY KEY, destination TEXT NOT NULL UNIQUE, mode INTEGER NOT NULL,
 epoch INTEGER NOT NULL, state INTEGER NOT NULL, seal BLOB NOT NULL, proof BLOB NOT NULL
) STRICT;
CREATE TABLE artifacts (
 run TEXT NOT NULL REFERENCES runs(run), name TEXT NOT NULL, producer INTEGER NOT NULL,
 digest TEXT NOT NULL, payload BLOB NOT NULL, proof BLOB NOT NULL, PRIMARY KEY (run, name)
) STRICT;
CREATE TABLE selected (
 run TEXT NOT NULL, name TEXT NOT NULL, PRIMARY KEY (run, name),
 FOREIGN KEY (run, name) REFERENCES artifacts(run, name)
) STRICT;
";

type Tag = Hmac<Sha256>;

#[derive(Clone)]
pub struct Broker(Arc<Inner>);

struct Inner {
    db: Mutex<Connection>,
    key: Zeroizing<[u8; 32]>,
}

/// Host authority for a single immutable attempt. Never lend this to a model.
#[derive(Clone)]
pub struct Run {
    pub(crate) broker: Broker,
    pub(crate) id: String,
    pub(crate) destination: String,
    pub(crate) mode: Mode,
    pub(crate) epoch: u32,
}

#[derive(Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum State {
    Open = 0,
    Prepared,
    Installed,
    Cancelled,
    Withdrawn,
}

pub(crate) fn require_new(n: usize) -> Result<()> {
    if n == 1 { Ok(()) } else { Err(Error::Occupied) }
}

impl Broker {
    /// Only call inside an access-controlled service directory. The host holds
    /// the secret outside the vault, repository, model contexts and packages.
    pub fn create(path: impl AsRef<Path>, key: [u8; 32]) -> Result<Self> {
        let path = path.as_ref();
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        options.open(path)?.sync_all()?;
        let broker = Self::connect(path, key)?;
        broker.transaction(true, |db| {
            db.execute_batch(INIT)?;
            db.execute(
                "INSERT INTO owner VALUES(1, ?1)",
                [broker.tag(&[b"trame.vault/1"])],
            )?;
            Ok(())
        })?;
        Ok(broker)
    }

    pub fn open(path: impl AsRef<Path>, key: [u8; 32]) -> Result<Self> {
        let broker = Self::connect(path.as_ref(), key)?;
        broker.transaction(false, |db| {
            let tag: Vec<u8> =
                db.query_row("SELECT proof FROM owner WHERE id=1", [], |r| r.get(0))?;
            broker
                .mac(&[b"trame.vault/1"])
                .verify_slice(&tag)
                .map_err(|_| Error::Denied)
        })?;
        Ok(broker)
    }

    fn connect(path: &Path, key: [u8; 32]) -> Result<Self> {
        let meta = path.symlink_metadata()?;
        if !meta.is_file() || meta.is_symlink() {
            return Err(Error::Denied);
        }
        let db = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_NOFOLLOW
                | OpenFlags::SQLITE_OPEN_PRIVATE_CACHE,
        )?;
        db.busy_timeout(Duration::from_secs(5))?;
        db.execute_batch(
            "PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;",
        )?;
        Ok(Self(Arc::new(Inner {
            db: Mutex::new(db),
            key: Zeroizing::new(key),
        })))
    }

    pub(crate) fn transaction<T>(
        &self,
        write: bool,
        action: impl FnOnce(&Connection) -> Result<T>,
    ) -> Result<T> {
        let mut db = self.0.db.lock().map_err(|_| Error::Lock)?;
        let behavior = if write {
            TransactionBehavior::Immediate
        } else {
            TransactionBehavior::Deferred
        };
        let tx = db.transaction_with_behavior(behavior)?;
        let result = action(&tx)?;
        tx.commit()?;
        Ok(result)
    }

    // Include context and field boundaries in each authenticated record.
    fn mac(&self, fields: &[&[u8]]) -> Tag {
        let mut mac = Tag::new_from_slice(self.0.key.as_ref()).expect("fixed HMAC key size");
        for field in fields {
            mac.update(&(field.len() as u64).to_le_bytes());
            mac.update(field);
        }
        mac
    }

    fn tag(&self, fields: &[&[u8]]) -> Vec<u8> {
        self.mac(fields).finalize().into_bytes().to_vec()
    }

    pub fn reserve(&self, id: &str, destination: &str, mode: Mode, epoch: u32) -> Result<Run> {
        if !valid_id(id) || !valid_id(destination) {
            return Err(Error::Name);
        }
        let run = Run {
            broker: self.clone(),
            id: id.into(),
            destination: destination.into(),
            mode,
            epoch,
        };
        let proof = run.proof(State::Open, &[]).finalize().into_bytes().to_vec();
        self.transaction(true, |db| {
            require_new(db.execute(
                "INSERT INTO runs VALUES(?1,?2,?3,?4,0,x'',?5) ON CONFLICT DO NOTHING",
                params![id, destination, mode as u8, epoch, proof],
            )?)
        })?;
        Ok(run)
    }

    pub fn resume(&self, id: &str) -> Result<Run> {
        self.transaction(false, |db| self.load(db, id))
    }

    pub(crate) fn load(&self, db: &Connection, id: &str) -> Result<Run> {
        let (destination, mode, epoch) = db
            .query_row(
                "SELECT destination, mode, epoch FROM runs WHERE run=?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?
            .ok_or(Error::Missing)?;
        let run = Run {
            broker: self.clone(),
            id: id.into(),
            destination,
            mode: Mode::parse(mode)?,
            epoch,
        };
        run.state(db)?;
        Ok(run)
    }
}

impl Run {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn mode(&self) -> Mode {
        self.mode
    }
    pub fn epoch(&self) -> u32 {
        self.epoch
    }
    pub fn destination(&self) -> &str {
        &self.destination
    }

    fn proof(&self, state: State, seal: &[u8]) -> Tag {
        self.broker.mac(&[
            b"attempt/1",
            self.id.as_bytes(),
            self.destination.as_bytes(),
            &[self.mode as u8],
            &self.epoch.to_le_bytes(),
            &[state as u8],
            seal,
        ])
    }

    pub(crate) fn state(&self, db: &Connection) -> Result<(State, Vec<u8>)> {
        let (n,seal,proof): (u8,Vec<u8>,Vec<u8>) = db.query_row(
            "SELECT state,seal,proof FROM runs WHERE run=?1 AND destination=?2 AND mode=?3 AND epoch=?4",
            params![self.id,self.destination,self.mode as u8,self.epoch],
            |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?))
        ).optional()?.ok_or(Error::Mismatch)?;
        let state = match n {
            0 => State::Open,
            1 => State::Prepared,
            2 => State::Installed,
            3 => State::Cancelled,
            4 => State::Withdrawn,
            _ => return Err(Error::Mismatch),
        };
        self.proof(state, &seal)
            .verify_slice(&proof)
            .map_err(|_| Error::Mismatch)?;
        Ok((state, seal))
    }

    pub(crate) fn transition(&self, db: &Connection, state: State, seal: &[u8]) -> Result<()> {
        let proof = self.proof(state, seal).finalize().into_bytes().to_vec();
        require_new(db.execute(
            "UPDATE runs SET state=?2,seal=?3,proof=?4 WHERE run=?1",
            params![self.id, state as u8, seal, proof],
        )?)
    }

    fn origin(&self, actor: Role, artifact: &Artifact) -> Tag {
        self.broker.mac(&[
            b"binding/1",
            self.id.as_bytes(),
            self.destination.as_bytes(),
            &[self.mode as u8],
            &self.epoch.to_le_bytes(),
            &[actor as u8],
            artifact.name.as_bytes(),
            &artifact.bytes.to_le_bytes(),
            artifact.sha256.as_bytes(),
        ])
    }

    pub(crate) fn write(&self, name: &str, actor: Role, bytes: &[u8]) -> Result<Artifact> {
        if Role::permitted_writer(name, self.mode)? != actor {
            return Err(Error::Denied);
        }
        let a = Artifact::of(name, bytes)?;
        let tag = self.origin(actor, &a).finalize().into_bytes().to_vec();
        self.broker.transaction(true, |db| {
            if self.state(db)?.0 != State::Open {
                return Err(Error::Closed);
            }
            require_new(db.execute(
                "INSERT INTO artifacts VALUES(?1,?2,?3,?4,?5,?6)
                 ON CONFLICT(run,name) DO NOTHING",
                params![self.id, name, actor as u8, a.sha256, bytes, tag],
            )?)
        })?;
        Ok(a)
    }

    pub(crate) fn fetch(&self, db: &Connection, name: &str) -> Result<(Artifact, Role, Vec<u8>)> {
        let (value, digest, payload, tag): (u8, String, Vec<u8>, Vec<u8>) = db
            .query_row(
                "SELECT producer,digest,payload,proof FROM artifacts WHERE run=?1 AND name=?2",
                params![self.id, name],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?
            .ok_or(Error::Missing)?;
        let role = Role::permitted_writer(name, self.mode)?;
        let a = Artifact::of(name, &payload)?;
        if role as u8 != value || a.sha256 != digest {
            return Err(Error::Mismatch);
        }
        self.origin(role, &a)
            .verify_slice(&tag)
            .map_err(|_| Error::Mismatch)?;
        Ok((a, role, payload))
    }

    pub(crate) fn collect(&self, db: &Connection, refs: &[Artifact]) -> Result<Snapshot> {
        let mut view = Snapshot::default();
        for r in refs {
            if view.0.contains_key(&r.name) {
                return Err(Error::Mismatch);
            }
            let data = self.fetch(db, &r.name)?;
            if &data.0 != r {
                return Err(Error::Mismatch);
            }
            view.0.insert(r.name.clone(), data);
        }
        Ok(view)
    }

    pub fn snapshot(&self, refs: &[Artifact]) -> Result<Snapshot> {
        self.broker.transaction(false, |db| {
            self.state(db)?;
            self.collect(db, refs)
        })
    }

    pub fn read_verified(&self, r: &Artifact) -> Result<Vec<u8>> {
        let view = self.snapshot(std::slice::from_ref(r))?;
        Ok(view.0.into_values().next().ok_or(Error::Missing)?.2)
    }

    pub fn producer(&self, r: &Artifact) -> Result<Role> {
        self.snapshot(std::slice::from_ref(r))?.producer(&r.name)
    }

    /// The coordinator can recover a lost role reference, after full verification.
    pub fn binding(&self, name: &str) -> Result<Artifact> {
        self.broker.transaction(false, |db| {
            self.state(db)?;
            Ok(self.fetch(db, name)?.0)
        })
    }
}
