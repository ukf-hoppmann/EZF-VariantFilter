//! Unit tests of the filter engine structure (`Application/filter_engine`): the filter traits,
//! the stage runner, the factory, the tuning, and the individual filters.
#[path = "../../../filter/common.rs"]
mod common;

#[path = "../../../helpers/trim_oracle.rs"]
mod trim_oracle;

mod support;

mod factory;
mod filters;
mod moi;
mod parents;
mod pipeline;
mod projection;
mod response;
mod runner;
mod tuning;
