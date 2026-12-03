//! EasyApi: parse a Spring MVC method and copy, export, preview, or upload it.

mod commands;
mod config;
mod export;
mod integrations;
mod java;
mod model;
mod spring;

use openidea_plugin::{
    Error, Invocation, Plugin, endpoints::Endpoint, endpoints::EndpointsProvider, register_plugin,
};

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

impl EndpointsProvider for EasyApi {
    fn endpoints(&mut self, ctx: &Invocation) -> Result<Vec<Endpoint>, Error> {
        commands::endpoints(ctx)
    }
}

register_plugin!(EasyApi, endpoints);
