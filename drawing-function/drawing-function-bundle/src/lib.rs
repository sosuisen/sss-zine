//! Checks the default drawing function plugins and lays them out for the zip file of a release.

mod collect;
mod list;
mod problem;

pub use collect::collect;
pub use list::{Entry, LICENSES, parse, plan};
pub use problem::Problem;
