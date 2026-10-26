//! A parent module whose `use` the child reaches through `use super::*;`, as
//! pm's test modules reach pm_check.
#[allow(unused_imports)]
use chk::{check, check_eq};

pub mod child;
