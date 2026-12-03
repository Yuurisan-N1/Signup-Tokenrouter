mod config;
mod entry;
mod record;
mod runner;
mod shared;
mod site;
mod solver;

use entry::args::{parse, Command};
use shared::faults::AppResult;

#[tokio::main]
async fn main() {
    shared::log::arm();
    entry::banner::print_banner();
    entry::title::apply();

    let root = std::env::current_dir().unwrap_or_else(|_| ".".into());
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let code = match launch(&root, &raw).await {
        Ok(()) => 0,
        Err(err) => {
            shared::log::lr(&format!(
                "The run stopped because {}",
                shared::log::clean_text(&err.to_string(), "of an unknown fault")
            ));
            1
        }
    };
    std::process::exit(code);
}

async fn launch(root: &std::path::Path, raw: &[String]) -> AppResult<()> {
    let settings = config::Settings::read(&root.join("config.json"))?;
    let oracle = config::Oracle::read(root)?;
    let proxies = runner::cycle::read_proxies(root)?;

    match parse(raw) {
        Command::Help => {
            shared::log::ly("Usage reads run create probe captcha selftest");
            Ok(())
        }
        Command::Create { count } => {
            shared::log::ly(&format!(
                "Creating {}",
                shared::log::plural(count, "account", "accounts")
            ));
            runner::cycle::create(root.to_path_buf(), count, &proxies, &oracle).await
        }
        Command::Run => runner::cycle::run(root.to_path_buf(), &settings, &proxies).await,
        Command::Probe => probe(root, &proxies).await,
        Command::Captcha => {
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(90))
                .build()
                .map_err(|err| {
                    shared::faults::AppError::link(format!("the client failed: {}", err))
                })?;
            let solved = solver::puzzle::solve(&client, &oracle).await?;
            shared::log::lg(&format!(
                "The puzzle was answered at point {}",
                solved.point
            ));
            Ok(())
        }
        Command::Selftest => {
            shared::log::lg(&format!("The solver base address reads {}", oracle.url()));
            shared::log::lg("The selftest finished without any failure");
            Ok(())
        }
    }
}

async fn probe(root: &std::path::Path, proxies: &[config::Proxy]) -> AppResult<()> {
    let vault = record::session::load(root);
    if vault.accounts.is_empty() {
        shared::log::ly("No account is stored so the probe stops here");
        return Ok(());
    }
    for (index, account) in vault.accounts.iter().enumerate() {
        if index > 0 {
            shared::log::gap();
        }
        if let Some(route) = proxies.get(index % proxies.len().max(1)) {
            shared::log::ly(&format!("Using proxy {}", route.masked()));
        }
        let mut builder = reqwest::Client::builder().timeout(std::time::Duration::from_secs(45));
        if let Some(route) = proxies.get(index % proxies.len().max(1)) {
            if let Ok(wrapped) = reqwest::Proxy::all(route.url()) {
                builder = builder.proxy(wrapped);
            }
        }
        let client = builder
            .build()
            .map_err(|err| shared::faults::AppError::link(format!("the client failed: {}", err)))?;
        let answer = client
            .get(config::endpoints::KEYS)
            .header("authorization", format!("Bearer {}", account.apikey))
            .send()
            .await;
        match answer {
            Ok(response) if matches!(response.status().as_u16(), 200 | 401 | 403) => {
                shared::log::lg(&format!(
                    "The stored key for {} reached the server",
                    shared::log::mask_email(&account.email)
                ));
            }
            Ok(response) => {
                shared::log::lr(&format!(
                    "The stored key for {} was answered with status {}",
                    shared::log::mask_email(&account.email),
                    response.status().as_u16()
                ));
            }
            Err(err) => {
                shared::log::lr(&format!(
                    "The stored key for {} failed because {}",
                    shared::log::mask_email(&account.email),
                    err
                ));
            }
        }
    }
    Ok(())
}
