//! The dispatcher of sss-zine.
//!
//! This crate hands the events of the screen to the model (`sss-zine-core`).
//! It hands the effects that the model returns to the file access (`sss-zine-infra`), and
//! the answers back to the model.
//! It keeps no state.
