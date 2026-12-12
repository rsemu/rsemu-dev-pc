//! The catalog these tests read, narrowed to this crate.
//!
//! In rsemu the tests called `rsemu::machine::catalog`'s free functions,
//! which compose every family in the build. Here the same calls answer from a
//! catalog holding only `rsemu_dev_pc::register` (and, through it, the
//! families its boards name) and the x86 core's, so each test reads as it did
//! there.
//!
//! Each test file includes this module and uses only some of it.
#![allow(dead_code)]

use rsemu_core::Registry;
use rsemu_core::Result;
use rsemu_core::machine::realize::Bindings;
use rsemu_core::machine::{BuildOptions, Catalog, CatalogEntry, ClassTable};

/// This crate's families, registered into an empty catalog.
pub(crate) fn compose() -> Result<Catalog> {
    let mut c = Catalog::new();
    rsemu_dev_pc::register(&mut c)?;
    // The composed catalog registered the core whenever `cpu-x86` was on,
    // board or no board; the tests that build their own board rely on it.
    #[cfg(feature = "cpu-x86")]
    rsemu_cpu_x86::register(&mut c)?;
    Ok(c)
}

/// The shipped board named `name`, if this build has it.
pub(crate) fn machine(name: &str) -> Option<&'static CatalogEntry> {
    compose().ok()?.machine(name)
}

/// [`BuildOptions`] wired to the catalog.
pub(crate) fn build_options() -> Result<BuildOptions> {
    Ok(compose()?.build_options())
}

/// Every class the catalog can construct.
pub(crate) fn registry() -> Result<Registry> {
    Ok(compose()?.registry().clone())
}

/// The classes that take part in the memory map and the wire graph.
pub(crate) fn bindings() -> Result<Bindings> {
    Ok(compose()?.bindings().clone())
}

/// What the validator checks a machine file against.
pub(crate) fn classes() -> ClassTable {
    compose()
        .expect("this crate's families compose")
        .classes()
        .clone()
}
