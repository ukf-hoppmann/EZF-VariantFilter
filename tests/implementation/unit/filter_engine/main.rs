//! Unit tests of the filter engine structure (`Application/filter_engine`): the filter traits,
//! the stage runner, the factory, the tuning, and the individual filters.
#[path = "../../../helpers/filter_fixtures.rs"]
mod common;

#[path = "../../../helpers/annotation_oracle.rs"]
mod annotation_oracle;

#[path = "../../../helpers/response_shape.rs"]
mod response_shape;

#[path = "../../../helpers/trim_oracle.rs"]
mod trim_oracle;

#[path = "../../../helpers/trio_generator.rs"]
mod trio_generator;

mod support;

mod factory;
mod filters;
mod lookups;
mod moi;
mod parents;
mod pipeline;
mod projection;
mod run;
mod response;
mod runner;
mod tuning;
