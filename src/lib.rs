//! EasyApi: locate a Spring MVC method in the focused Java editor and copy its URL.
//!
//! Phase 1 reads one file. Export, upload, and project rules are later phases;
//! their modules are reserved so every channel can share [`model`] once it exists.

mod commands;
mod config;
mod export;
mod integrations;
mod java;
mod model;
mod spring;

use openidea_plugin::{Error, Invocation, Plugin, register_plugin};

#[derive(Default)]
struct EasyApi;

impl Plugin for EasyApi {
    fn run_command(
        &mut self,
        id: &str,
        ctx: &Invocation,
        arg: Option<&str>,
    ) -> Result<Option<String>, Error> {
        commands::run(id, ctx, arg)
    }
}

register_plugin!(EasyApi);
