//! CLI compilation commands sharing the canonical `syllog-workspace` compilation authority.

pub mod add;
pub mod build;
pub mod dev;
pub mod fetch;
pub mod inspect;
pub mod new;
pub mod publish;
pub mod run;
pub mod test;
pub mod vendor;

use std::path::Path;

pub(crate) use syllog_workspace::{
    project_source_paths, validate_lock_graph, verify_locked_archive,
};

pub(crate) struct CompiledProgram {
    pub(crate) mir: syllog_ir::MirProgram,
    pub(crate) async_frames: Vec<syllog_ir::AsyncStateMachine>,
    pub(crate) capabilities: syllog_ir::CapabilityManifest,
}

pub(crate) fn compile_program(path: &Path) -> anyhow::Result<Option<CompiledProgram>> {
    let compilation = syllog_workspace::compile_path(path)?;
    if !compilation.success() {
        eprint!("{}", compilation.render_human_diagnostics());
        return Ok(None);
    }
    let mir = compilation
        .mir
        .context("successful compilation must produce verified MIR")?;
    let capabilities = compilation
        .capabilities
        .context("successful compilation must produce capability manifest")?;
    Ok(Some(CompiledProgram {
        mir,
        async_frames: compilation.async_frames,
        capabilities,
    }))
}

use anyhow::Context;
