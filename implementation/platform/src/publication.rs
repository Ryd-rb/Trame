//! Transactional publication port. The publisher service checks chapter 18
//! semantics against the selected exact bytes. This module owns storage and
//! visibility, never the truth of a proof or the identity of a human.
use crate::{Artifact, Broker, Error, Mode, Result, Run, Snapshot, store::State};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

/// A persisted preparation receipt. Record it outside the package before commit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ticket {
    pub run: String,
    pub destination: String,
    pub epoch: u32,
    pub mode: Mode,
    pub manifest: Artifact,
    pub seal: [u8; 32],
}

/// A transactionally consistent verified copy, never a path for a second read.
pub struct Installation {
    pub ticket: Ticket,
    pub objects: Snapshot,
}

/// A capability held only by the publication service.
pub struct Publisher(Run);

const REQUIRED: &[&str] = &[
    "objective",
    "history",
    "contract",
    "review",
    "independent",
    "request",
    "policy",
    "binary",
    "verdict",
    "provenance",
    "replay",
    "admission",
    "manifest",
];

impl Run {
    pub fn publisher(&self) -> Result<Publisher> {
        if self.mode == Mode::Example {
            return Err(Error::Denied);
        }
        Ok(Publisher(self.clone()))
    }

    /// Withdrawals retain the installed identity and block future use.
    pub fn cancel(&self) -> Result<()> {
        self.broker.transaction(true, |db| {
            let (prior, seal) = self.state(db)?;
            let next = match prior {
                State::Open | State::Prepared => State::Cancelled,
                State::Installed => State::Withdrawn,
                State::Withdrawn | State::Cancelled => return Ok(()),
            };
            self.transition(db, next, &seal)
        })
    }

    fn ticket(&self, objects: &Snapshot) -> Result<Ticket> {
        if self.mode == Mode::Example {
            return Err(Error::Denied);
        }
        for name in REQUIRED
            .iter()
            .copied()
            .chain((self.mode == Mode::Trial).then_some("trial"))
        {
            if objects.get(name)?.is_empty() {
                return Err(Error::Missing);
            }
        }
        let manifest = objects.0.get("manifest").ok_or(Error::Missing)?.0.clone();
        let mut h = Sha256::new();
        h.update(b"trame.selection/1");
        for (reference, actor, _) in objects.0.values() {
            h.update([reference.name.len() as u8]);
            h.update(reference.name.as_bytes());
            h.update([*actor as u8]);
            h.update(reference.bytes.to_le_bytes());
            h.update(reference.sha256.as_bytes());
        }
        Ok(Ticket {
            run: self.id.clone(),
            destination: self.destination.clone(),
            epoch: self.epoch,
            mode: self.mode,
            manifest,
            seal: h.finalize().into(),
        })
    }

    fn inspect(&self, db: &Connection, seal: &[u8]) -> Result<Installation> {
        let mut query = db.prepare("SELECT name FROM selected WHERE run=?1 ORDER BY name")?;
        let mut objects = Snapshot::default();
        for row in query.query_map([&self.id], |r| r.get::<_, String>(0))? {
            let name = row?;
            let data = self.fetch(db, &name)?;
            if objects.0.insert(name, data).is_some() {
                return Err(Error::Mismatch);
            }
        }
        let ticket = self.ticket(&objects)?;
        if ticket.seal != seal {
            return Err(Error::Mismatch);
        }
        Ok(Installation { ticket, objects })
    }
}

impl Publisher {
    /// Freeze the exact selected set privately. This prevents subsequent writes.
    pub fn prepare(&self, selected: &[Artifact]) -> Result<Ticket> {
        let run = &self.0;
        run.broker.transaction(true, |db| {
            if run.state(db)?.0 != State::Open {
                return Err(Error::Closed);
            }
            let objects = run.collect(db, selected)?;
            let ticket = run.ticket(&objects)?;
            for a in objects.references() {
                db.execute(
                    "INSERT INTO selected VALUES(?1,?2)",
                    params![run.id, a.name],
                )?;
            }
            run.transition(db, State::Prepared, &ticket.seal)?;
            Ok(ticket)
        })
    }

    /// Reconstruct the durable prepared identity on restart.
    pub fn prepared(&self) -> Result<Ticket> {
        let run = &self.0;
        run.broker.transaction(false, |db| {
            let (state, seal) = run.state(db)?;
            if !matches!(state, State::Prepared | State::Installed) {
                return Err(Error::Closed);
            }
            Ok(run.inspect(db, &seal)?.ticket)
        })
    }

    /// The external gate must check the full closure and current policy on this
    /// exact snapshot. It runs under the publication transaction and must not
    /// reenter the broker. An error rolls back visibility. A new attempt at
    /// commit always requires a fresh gate call.
    pub fn commit(
        &self,
        expected: &Ticket,
        current_epoch: u32,
        gate: impl FnOnce(&Installation) -> Result<()>,
    ) -> Result<()> {
        let run = &self.0;
        run.broker.transaction(true, |db| {
            let (state, seal) = run.state(db)?;
            if state != State::Prepared {
                return Err(Error::Closed);
            }
            let package = run.inspect(db, &seal)?;
            if &package.ticket != expected || run.epoch != current_epoch {
                return Err(Error::Mismatch);
            }
            gate(&package)?;
            run.transition(db, State::Installed, &seal)
        })
    }

    /// A matching visible installation recovers the prior commit. A privately
    /// prepared one needs commit with a fresh current-policy decision.
    pub fn recover(&self, expected: &Ticket) -> Result<Option<Installation>> {
        let run = &self.0;
        run.broker.transaction(false, |db| {
            let (state, seal) = run.state(db)?;
            if !matches!(state, State::Prepared | State::Installed) {
                return Err(Error::Closed);
            }
            let package = run.inspect(db, &seal)?;
            if &package.ticket != expected {
                return Err(Error::Mismatch);
            }
            Ok((state == State::Installed).then_some(package))
        })
    }
}

impl Broker {
    /// The only public visibility port. Authentication of current external
    /// trust roots and offline replay remain mandatory before running a subject.
    pub fn installed(&self, destination: &str) -> Result<Option<Installation>> {
        self.transaction(false, |db| {
            let id: Option<String> = db
                .query_row(
                    "SELECT run FROM runs WHERE destination=?1",
                    [destination],
                    |r| r.get(0),
                )
                .optional()?;
            let Some(id) = id else { return Ok(None) };
            let run = self.load(db, &id)?;
            let (state, seal) = run.state(db)?;
            if run.destination != destination {
                return Err(Error::Mismatch);
            }
            if state != State::Installed {
                return Ok(None);
            }
            Ok(Some(run.inspect(db, &seal)?))
        })
    }
}
