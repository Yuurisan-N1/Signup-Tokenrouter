use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::config::egress::Proxy;
use crate::config::settings::Settings;
use crate::record::session;
use crate::runner::flow;
use crate::shared::faults::{AppError, AppResult};
use crate::shared::log::{countdown, gap, lg, lr, ly};

pub async fn run(
    root: std::path::PathBuf,
    settings: &Settings,
    proxies: &[Proxy],
) -> AppResult<()> {
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    if let Err(err) = ctrlc::set_handler(move || {
        flag.store(true, Ordering::SeqCst);
    }) {
        lr(&format!(
            "The interrupt handler could not be installed: {}",
            err
        ));
    }

    let mut round = 0usize;
    loop {
        if stop.load(Ordering::SeqCst) {
            lr("Script stopped by user");
            return Ok(());
        }
        round += 1;
        ly(&format!("Starting automation cycle number {}", round));

        let vault = session::load(&root);
        if vault.accounts.is_empty() {
            ly("No account is stored so this cycle skips the work");
        }
        for (index, account) in vault.accounts.iter().enumerate() {
            if index > 0 {
                gap();
            }
            if let Some(route) = proxies.get(index % proxies.len().max(1)) {
                ly(&format!("Using proxy {}", route.masked()));
            }
            lg(&format!(
                "The stored key for {} stays readable",
                crate::shared::log::mask_email(&account.email)
            ));
        }

        countdown(settings.sleep_seconds(), &stop).await;
        if stop.load(Ordering::SeqCst) {
            lr("Script stopped by user");
            return Ok(());
        }
        crate::entry::banner::print_banner();
    }
}

pub async fn create(
    root: std::path::PathBuf,
    count: usize,
    proxies: &[Proxy],
    oracle: &crate::config::Oracle,
) -> AppResult<()> {
    for index in 0..count {
        if index > 0 {
            gap();
        }
        if let Some(route) = proxies.get(index % proxies.len().max(1)) {
            ly(&format!("Using proxy {}", route.masked()));
        }
        match flow::one(&root, oracle, proxies.get(index % proxies.len().max(1))).await {
            Ok(account) => lg(&format!(
                "The account {} was stored with its key",
                crate::shared::log::mask_email(&account.email)
            )),
            Err(err) => lr(&format!("The account could not be created because {}", err)),
        }
    }
    let keys = crate::record::apikey::read(&root);
    lg(&format!(
        "Apikey.txt now holds {}",
        crate::shared::log::plural(keys.len(), "key", "keys")
    ));
    Ok(())
}

pub fn read_proxies(root: &std::path::Path) -> AppResult<Vec<Proxy>> {
    let path = root.join("proxy.txt");
    match std::fs::read_to_string(&path) {
        Ok(text) => Proxy::read_file(&text),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(err) => Err(AppError::settings(format!(
            "proxy.txt could not be read: {}",
            err
        ))),
    }
}
