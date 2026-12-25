// Copyright 2026 ScaryBandana
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//    http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::{process::ExitCode, time::Duration};

use reqwest::Client;
use time::macros::format_description;
use tracing::{error, info};
use tracing_subscriber::fmt::time::UtcTime;

use crate::{
    providers::factory::DdnsProviderFactory,
    utils::{config::ConfigFile, error::AppError},
};

mod providers;
mod utils;

#[tokio::main]
async fn main() -> Result<ExitCode, AppError> {
    tracing_subscriber::fmt()
        .with_timer(UtcTime::new(format_description!(
            "[year]-[month]-[day] [hour]:[minute]:[second] UTC"
        )))
        .with_target(false)
        .init();

    let pkg_name = env!("CARGO_PKG_NAME");
    let pkg_version = env!("CARGO_PKG_VERSION");
    let git_commit = env!("GIT_COMMIT");
    let git_branch = env!("GIT_BRANCH");
    let mut exit_code = ExitCode::SUCCESS;

    info!("{pkg_name} {pkg_version}-{git_commit}({git_branch})");

    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent(format!(
            "{pkg_name}/{pkg_version}-{git_commit}({git_branch}) (+https://github.com/ScaryBandana/ddnsupd)"
        ))
        .build()?;

    // TODO: Allow specifying the configuration file path via command-line arguments or environment variables.
    let config = ConfigFile::load_or_create_if_missing("config.json")?;

    info!("Loaded configuration with {} entries", config.entries.len());
    for entry in config.entries {
        let name = entry.name.clone();

        let provider = DdnsProviderFactory::create(entry)?;
        match provider.update_ddns_entry(&client).await {
            Ok(()) => info!("[{}] DDNS entry updated successfully", name),
            Err(e) => {
                error!("[{}] Failed to update DDNS entry: {}", name, e);
                exit_code = ExitCode::FAILURE;
            }
        }
    }

    Ok(exit_code)
}
