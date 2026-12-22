//! A completed trace can be checked in order without keeping earlier sites.
//! The streaming variant is private to the scanners. Public Machine instances
//! keep their original full-history contract.
use super::{Fault, Observed, Site};

/// Maximum number of events buffered inside a streaming scanner.
pub const TRACE_WINDOW: usize = 256;

#[cfg(trame_installed_frontend)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ScanSummary {
    pub status: u8,
    pub value: u64,
    pub ticks: u64,
}

#[cfg(trame_installed_frontend)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StreamError {
    Guest(Fault),
    /// The consumer declined a batch. Only earlier batches were accepted.
    Rejected {
        accepted: u64,
    },
}

type Consumer<'a> = dyn FnMut(&[Site]) -> bool + Send + Sync + 'a;

#[derive(Default)]
pub(super) struct Page {
    sites: Vec<Site>,
    delivered: u64,
    rejected: bool,
}

impl Page {
    fn flush(&mut self, accept: &mut Consumer<'_>) -> Result<(), Fault> {
        if self.rejected {
            return Err(Fault::Storage);
        }
        if !self.sites.is_empty() {
            if !accept(&self.sites) {
                // Use the VM's existing storage-stop path. The scanner
                // translates this to a distinct rejection at the API boundary.
                self.rejected = true;
                return Err(Fault::Storage);
            }
            self.delivered += self.sites.len() as u64;
            self.sites.clear();
        }
        Ok(())
    }
}

pub(super) enum Log<'a> {
    Full(Vec<Site>),
    #[cfg_attr(not(trame_installed_frontend), allow(dead_code))]
    Window(&'a mut Page, &'a mut Consumer<'a>),
}

impl Log<'_> {
    fn entries(&self, ticks: u64) -> (&[Site], usize) {
        match self {
            Self::Full(v) => (v, ticks as usize),
            Self::Window(page, _) => (&page.sites, (ticks - page.delivered) as usize),
        }
    }

    pub(super) fn completed(&self, ticks: u64) -> &[Site] {
        let (sites, n) = self.entries(ticks);
        &sites[..n]
    }

    pub(super) fn failed(&self, ticks: u64) -> Option<Site> {
        let (sites, n) = self.entries(ticks);
        sites.get(n).copied()
    }

    pub(super) fn begin(&mut self, ticks: u64, limit: u64, site: Site) -> Result<(), Fault> {
        // The previous branch or access has now updated its observation.
        // Never send the pending slot before that instruction commits.
        let sites = match self {
            Self::Full(v) => {
                v.truncate(ticks as usize);
                v
            }
            Self::Window(page, accept) => {
                page.sites.truncate((ticks - page.delivered) as usize);
                if page.sites.len() == TRACE_WINDOW {
                    page.flush(*accept)?;
                }
                &mut page.sites
            }
        };
        if ticks >= limit {
            return Err(Fault::Limit);
        }
        sites.try_reserve(1).map_err(|_| Fault::Storage)?;
        sites.push(site);
        Ok(())
    }

    pub(super) fn observe(&mut self, value: Observed) {
        let sites = match self {
            Self::Full(v) => v,
            Self::Window(page, _) => &mut page.sites,
        };
        sites.last_mut().expect("instruction tick").observed = value;
    }

    #[cfg(trame_installed_frontend)]
    pub(super) fn finish(self, ticks: u64) -> Result<Vec<Site>, Fault> {
        match self {
            Self::Full(v) => Ok(v),
            Self::Window(page, accept) => {
                page.sites.truncate((ticks - page.delivered) as usize);
                page.flush(accept)?;
                debug_assert_eq!(page.delivered, ticks);
                Ok(Vec::new())
            }
        }
    }
}

#[cfg(trame_installed_frontend)]
/// Bounded delivery through the selected frontend stage. See
/// [stream_record] for the consumer contract and [super::RecordScan]
/// for the meaning of the status and value.
pub fn stream_module(
    stage: super::ScanStage,
    input: &[u8],
    scratch: &mut [u8],
    budget: u64,
    mut accept: impl FnMut(&[Site]) -> bool + Send + Sync,
) -> Result<ScanSummary, StreamError> {
    let mut page = Page::default();
    page.sites
        .try_reserve_exact(TRACE_WINDOW)
        .map_err(|_| StreamError::Guest(Fault::Storage))?;
    let result = super::run_scan::<true>(
        stage,
        input,
        scratch,
        budget,
        Log::Window(&mut page, &mut accept),
    );
    if page.rejected {
        return Err(StreamError::Rejected {
            accepted: page.delivered,
        });
    }
    let scan = result.map_err(StreamError::Guest)?;
    Ok(ScanSummary {
        status: scan.status,
        value: scan.value,
        ticks: scan.ticks,
    })
}

#[cfg(trame_installed_frontend)]
/// Run the traced compact record scanner with bounded internal trace storage.
/// The consumer sees completed sites once in order, even on a guest fault.
/// Returning false stops the scan without retry or a successful result.
/// Treat the trace and scratch as private until success. Only status zero
/// accepts the syntax. When comparing an expected stream, check EOF too.
pub fn stream_record(
    input: &[u8],
    scratch: &mut [u8],
    budget: u64,
    accept: impl FnMut(&[Site]) -> bool + Send + Sync,
) -> Result<ScanSummary, StreamError> {
    stream_module(super::ScanStage::Record, input, scratch, budget, accept)
}

#[cfg(trame_installed_frontend)]
/// Run the declaration scanner with the same delivery contract as
/// [`stream_record`]. The scratch index belongs to this exact input only.
pub fn stream_headers(
    input: &[u8],
    scratch: &mut [u8],
    budget: u64,
    accept: impl FnMut(&[Site]) -> bool + Send + Sync,
) -> Result<ScanSummary, StreamError> {
    stream_module(super::ScanStage::Headers, input, scratch, budget, accept)
}
