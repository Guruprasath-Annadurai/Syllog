//! Command-line entry point for the Syllog compiler front end.

mod commands;

use anyhow::{Context, bail};
use std::env;
use std::path::Path;
use std::process::ExitCode;
use syllog_workspace::compile_path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DiagnosticFormat {
    Human,
    Json,
}

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_target(false)
        .compact()
        .init();

    match execute(env::args().skip(1)) {
        Ok(exit_code) => exit_code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn execute(mut args: impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let command = args.next().unwrap_or_else(|| "help".to_owned());
    match command.as_str() {
        "check" => execute_check(&mut args),
        "build" => execute_build(&mut args),
        "run" => execute_run(&mut args),
        "dev" => execute_dev(&mut args),
        "test" => execute_test(&mut args),
        "inspect" => execute_inspect(&mut args),
        "schema" => execute_schema(&mut args),
        "new" => execute_new(&mut args),
        "add" => execute_add(&mut args),
        "vendor" => execute_vendor(&mut args),
        "fetch" => execute_fetch(&mut args),
        "publish" => execute_publish(&mut args),
        "fmt" => execute_fmt(&mut args),
        "lsp" => execute_lsp(&mut args),
        "help" | "--help" | "-h" => {
            println!(
                "Syllog compiler\n\nUSAGE:\n    syllog new NAME [--template basic|agent|native]\n    syllog add NAME@RANGE\n    syllog fetch --registry URL\n    syllog vendor\n    syllog publish --dry-run\n    syllog publish --registry URL --nonce VALUE --source-revision ID\n    syllog check <file.syl|project> [--json|--diagnostic-format=json]\n    syllog fmt [<path>...] [--check]\n    syllog lsp\n    syllog dev [--json-events] [--once]\n    syllog test [--json]\n    syllog inspect project|hir|capabilities [--json]\n    syllog build <file.syl|project> --target wasm32-syllog --output PATH\n    syllog run <file.syl|project> [--fuel N] [--memory-bytes N]\n    syllog schema manifest"
            );
            Ok(ExitCode::SUCCESS)
        }
        "version" | "--version" | "-V" => {
            println!("syllog {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        other => {
            bail!(
                "unknown command '{other}'; expected new, add, fetch, vendor, publish, check, fmt, lsp, dev, test, inspect, build, run, schema, or version"
            )
        }
    }
}

fn execute_add(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let specification = args.next().context("usage: syllog add NAME@RANGE")?;
    if let Some(argument) = args.next() {
        bail!("unexpected add argument '{argument}'");
    }
    commands::add::execute(&env::current_dir()?, &specification)
}

fn execute_vendor(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    if let Some(argument) = args.next() {
        bail!("unexpected vendor argument '{argument}'");
    }
    commands::vendor::execute(&env::current_dir()?)
}

fn execute_fetch(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let mut registry = None;
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--registry" => registry = args.next(),
            _ => bail!("unexpected fetch argument '{argument}'"),
        }
    }
    let registry = registry.context("fetch requires --registry URL")?;
    let token =
        env::var("SYLLOG_REGISTRY_TOKEN").context("fetch requires SYLLOG_REGISTRY_TOKEN")?;
    tokio::runtime::Runtime::new()?.block_on(commands::fetch::execute(
        &env::current_dir()?,
        &registry,
        token,
    ))
}

fn execute_publish(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let mut dry_run = false;
    let mut registry = None;
    let mut nonce = None;
    let mut source_revision = None;
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--dry-run" => dry_run = true,
            "--registry" => registry = args.next(),
            "--nonce" => nonce = args.next(),
            "--source-revision" => source_revision = args.next(),
            _ => bail!("unexpected publish argument '{argument}'"),
        }
    }
    if dry_run {
        if registry.is_some() || nonce.is_some() || source_revision.is_some() {
            bail!("--dry-run cannot be combined with network publication options");
        }
        return commands::publish::execute(&env::current_dir()?);
    }
    let registry = registry.context("publish requires --registry URL or --dry-run")?;
    let nonce = nonce.context("network publish requires --nonce VALUE")?;
    let source_revision =
        source_revision.context("network publish requires --source-revision ID")?;
    let token = env::var("SYLLOG_REGISTRY_TOKEN")
        .context("network publish requires SYLLOG_REGISTRY_TOKEN")?;
    let seed = parse_seed(
        &env::var("SYLLOG_PUBLISHER_SEED_HEX")
            .context("network publish requires SYLLOG_PUBLISHER_SEED_HEX")?,
    )?;
    tokio::runtime::Runtime::new()?.block_on(commands::publish::execute_remote(
        &env::current_dir()?,
        &registry,
        &nonce,
        &source_revision,
        token,
        seed,
    ))
}

fn parse_seed(encoded: &str) -> anyhow::Result<[u8; 32]> {
    if encoded.len() != 64 || !encoded.is_ascii() {
        bail!("SYLLOG_PUBLISHER_SEED_HEX must contain exactly 64 hexadecimal characters");
    }
    let mut seed = [0; 32];
    for (index, slot) in seed.iter_mut().enumerate() {
        let start = index * 2;
        *slot = u8::from_str_radix(&encoded[start..start + 2], 16)
            .context("SYLLOG_PUBLISHER_SEED_HEX contains non-hexadecimal characters")?;
    }
    Ok(seed)
}

fn execute_test(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let mut json = false;
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            _ => bail!("unknown test option '{argument}'"),
        }
    }
    commands::test::execute(&env::current_dir()?, json)
}

fn execute_inspect(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let subject = args
        .next()
        .context("usage: syllog inspect project|hir|capabilities [--json]")?;
    let mut json = false;
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            _ => bail!("unknown inspect option '{argument}'"),
        }
    }
    commands::inspect::execute(&env::current_dir()?, &subject, json)
}

fn execute_dev(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let mut json_events = false;
    let mut once = false;
    for argument in args {
        match argument.as_str() {
            "--json-events" => json_events = true,
            "--once" => once = true,
            _ => bail!("unknown dev option '{argument}'"),
        }
    }
    commands::dev::execute(&env::current_dir()?, json_events, once)
}

fn execute_check(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let path = args
        .next()
        .context("usage: syllog check <file.syl> [--json]")?;
    let mut format = DiagnosticFormat::Human;
    for argument in args {
        format = match argument.as_str() {
            "--json" | "--diagnostic-format=json" => DiagnosticFormat::Json,
            "--diagnostic-format=human" => DiagnosticFormat::Human,
            _ => bail!("unknown option '{argument}'; expected --json or --diagnostic-format=json"),
        };
    }
    check_file(Path::new(&path), format)
}

fn execute_build(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let path = args
        .next()
        .context("usage: syllog build <file.syl> --target wasm32-syllog --output PATH")?;
    let mut target = None;
    let mut output = None;
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--target" => target = args.next(),
            "--output" | "-o" => output = args.next(),
            _ => bail!("unknown build option '{argument}'"),
        }
    }
    commands::build::execute(
        Path::new(&path),
        target.as_deref().unwrap_or("wasm32-syllog"),
        Path::new(output.as_deref().context("build requires --output PATH")?),
    )
}

fn execute_run(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let path = args
        .next()
        .context("usage: syllog run <file.syl> [--fuel N] [--memory-bytes N]")?;
    let mut fuel = 1_000_000_u64;
    let mut memory_bytes = 64 * 1024 * 1024_usize;
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--fuel" => {
                fuel = args
                    .next()
                    .context("--fuel requires an integer")?
                    .parse()
                    .context("invalid --fuel value")?;
            }
            "--memory-bytes" => {
                memory_bytes = args
                    .next()
                    .context("--memory-bytes requires an integer")?
                    .parse()
                    .context("invalid --memory-bytes value")?;
            }
            _ => bail!("unknown run option '{argument}'"),
        }
    }
    commands::run::execute(Path::new(&path), fuel, memory_bytes)
}

fn execute_schema(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let schema = args.next().context("usage: syllog schema manifest")?;
    if schema != "manifest" {
        bail!("unknown schema '{schema}'; expected manifest");
    }
    if let Some(argument) = args.next() {
        bail!("unexpected schema argument '{argument}'");
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&syllog_project::manifest_schema())?
    );
    Ok(ExitCode::SUCCESS)
}

fn execute_new(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let name = args
        .next()
        .context("usage: syllog new NAME [--template basic|agent|native]")?;
    let mut template = "basic".to_owned();
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--template" => template = args.next().context("--template requires a name")?,
            _ => bail!("unknown new option '{argument}'"),
        }
    }
    commands::new::execute(&env::current_dir()?, &name, &template)
}

fn execute_fmt(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    let mut check_only = false;
    let mut paths = Vec::new();
    for argument in args {
        match argument.as_str() {
            "--check" => check_only = true,
            flag if flag.starts_with('-') => bail!("unknown fmt option '{flag}'"),
            path => paths.push(std::path::PathBuf::from(path)),
        }
    }
    if paths.is_empty() {
        paths.push(env::current_dir()?);
    }
    let mut files = Vec::new();
    for path in paths {
        if path.is_file() {
            files.push(path);
        } else {
            for candidate in syllog_workspace::collect_syl_sources(&path)? {
                let rel = candidate.strip_prefix(&path).unwrap_or(&candidate);
                let is_excluded = rel.components().any(|c| {
                    matches!(
                        c.as_os_str().to_str(),
                        Some("vendor" | ".syllog" | ".git" | "target")
                    )
                });
                if !is_excluded {
                    files.push(candidate);
                }
            }
        }
    }
    files.sort();
    files.dedup();

    let mut needs_formatting = false;
    for file in files {
        let original = std::fs::read_to_string(&file)
            .with_context(|| format!("could not read {}", file.display()))?;
        let formatted = syllog_fmt::format_source(&original)
            .with_context(|| format!("could not format {}", file.display()))?;
        if formatted != original {
            if check_only {
                eprintln!("would reformat {}", file.display());
                needs_formatting = true;
            } else {
                std::fs::write(&file, formatted)
                    .with_context(|| format!("could not write {}", file.display()))?;
                println!("formatted {}", file.display());
            }
        }
    }
    Ok(if needs_formatting {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

fn execute_lsp(args: &mut impl Iterator<Item = String>) -> anyhow::Result<ExitCode> {
    if let Some(argument) = args.next() {
        bail!("unexpected lsp argument '{argument}'");
    }
    syllog_lsp::LanguageServer::run_stdio()?;
    Ok(ExitCode::SUCCESS)
}

fn check_file(path: &Path, format: DiagnosticFormat) -> anyhow::Result<ExitCode> {
    let compilation = compile_path(path)?;

    match format {
        DiagnosticFormat::Human => {
            let rendered = compilation.render_human_diagnostics();
            if !rendered.is_empty() {
                eprint!("{rendered}");
            }
            if compilation.success() {
                let file_count = compilation.source_texts.len();
                println!(
                    "checked {} ({file_count} source file{}; parse → validate → resolve → type-check → ownership → effect-check → HIR → async frames → MIR → verify)",
                    path.display(),
                    if file_count == 1 { "" } else { "s" }
                );
            }
        }
        DiagnosticFormat::Json => {
            let report = compilation.editor_report();
            println!(
                "{}",
                serde_json::to_string(&report).context("could not serialize JSON diagnostics")?
            );
        }
    }

    Ok(if compilation.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::parse_seed;

    #[test]
    fn publisher_seed_rejects_non_ascii_without_panicking() {
        let encoded = "é".repeat(32);
        let error = parse_seed(&encoded).unwrap_err();
        assert!(error.to_string().contains("64 hexadecimal characters"));
    }
}
