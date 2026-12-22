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

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::{providers::provider::DdnsProvider, utils::error::AppError};

#[derive(Serialize, Deserialize, Debug)]
pub struct IonosDdnsProviderConfig {
    pub update_url: Url,
}

pub struct IonosDdnsProvider {
    config: IonosDdnsProviderConfig,
}

impl IonosDdnsProvider {
    pub fn new(config: IonosDdnsProviderConfig) -> Self {
        Self { config }
    }
}

#[async_trait]
impl DdnsProvider for IonosDdnsProvider {
    async fn update_ddns_entry(&self, client: &Client) -> Result<(), AppError> {
        client
            .get(self.config.update_url.clone())
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }
}
