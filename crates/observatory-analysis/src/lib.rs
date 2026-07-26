mod coverage;
mod crawler;
mod duplication;
mod guardrails;
mod impact;
mod metrics;
mod resolver;

pub use crawler::scan_project;
pub use impact::calculate_impact;
