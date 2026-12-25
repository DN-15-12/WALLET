//! Network access for the Core's RPC gateway.
//!
//! The Core performs no I/O itself: it asks the host to execute HTTP requests through the
//! `AlienProvider` trait and to provide small key/value and node stores. This module
//! implements those host traits and wraps `GemGateway` for the balance queries the UI needs.
//!
//! The HTTP transport is `ureq` with bundled root certificates. It does not depend on
//! platform certificate verifiers, so it behaves the same on Desktop and Android.

use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use gem_api::GemApiClient;
use gemstone::alien::{
    AlienClient, AlienError, AlienHttpMethod, AlienProvider, AlienResponse, AlienTarget,
    new_alien_client,
};
use gemstone::config::public::API_URL;
use gemstone::gateway::GemGateway;
use gemstone::services::error::GemServiceError;
use gemstone::services::node::{GemNodeService, GemNodeStore};
use gemstone::services::preferences::{GemPreferencesStore, GemSecureStore};
use primitives::node::Node;
use primitives::{AssetId, Chain};

use super::{BridgeError, TrackedAsset};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);

// ---- HTTP transport -----------------------------------------------------------------------

/// Executes the Core's HTTP requests.
#[derive(Debug)]
struct HttpProvider {
    agent: ureq::Agent,
}

impl HttpProvider {
    fn new() -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout(REQUEST_TIMEOUT)
            .user_agent(concat!("DNWALLET/", env!("CARGO_PKG_VERSION")))
            .build();
        Self { agent }
    }
}

#[async_trait]
impl AlienProvider for HttpProvider {
    async fn request(&self, target: AlienTarget) -> Result<Arc<AlienResponse>, AlienError> {
        let agent = self.agent.clone();
        tokio::task::spawn_blocking(move || execute(&agent, &target))
            .await
            .map_err(|error| AlienError::RequestError {
                msg: format!("request task failed: {error}"),
            })?
    }
}

fn method_name(method: &AlienHttpMethod) -> &'static str {
    match method {
        AlienHttpMethod::Get => "GET",
        AlienHttpMethod::Post => "POST",
        AlienHttpMethod::Put => "PUT",
        AlienHttpMethod::Delete => "DELETE",
        AlienHttpMethod::Head => "HEAD",
        AlienHttpMethod::Options => "OPTIONS",
        AlienHttpMethod::Patch => "PATCH",
    }
}

/// Performs one blocking HTTP request. HTTP error statuses are returned as normal responses;
/// the Core interprets them.
fn execute(agent: &ureq::Agent, target: &AlienTarget) -> Result<Arc<AlienResponse>, AlienError> {
    let mut request = agent.request(method_name(&target.method), &target.url);
    if let Some(headers) = &target.headers {
        for (name, value) in headers {
            request = request.set(name, value);
        }
    }

    let result = match &target.body {
        Some(body) => request.send_bytes(body),
        None => request.call(),
    };
    let response = match result {
        Ok(response) => response,
        Err(ureq::Error::Status(_, response)) => response,
        Err(ureq::Error::Transport(transport)) => {
            return Err(match transport.kind() {
                ureq::ErrorKind::Dns | ureq::ErrorKind::ConnectionFailed => AlienError::Offline,
                _ => AlienError::RequestError {
                    msg: transport.to_string(),
                },
            });
        }
    };

    let status = response.status();
    let headers: HashMap<String, String> = response
        .headers_names()
        .into_iter()
        .filter_map(|name| {
            response
                .header(&name)
                .map(|value| (name.clone(), value.to_string()))
        })
        .collect();

    let mut data = Vec::new();
    response
        .into_reader()
        .read_to_end(&mut data)
        .map_err(|error| AlienError::ResponseError {
            msg: error.to_string(),
        })?;

    Ok(Arc::new(AlienResponse::new(Some(status), headers, data)))
}

// ---- Host stores required by the Core -------------------------------------------------------

fn store_error(message: &str) -> GemServiceError {
    GemServiceError::Store {
        msg: message.to_string(),
    }
}

/// In-memory key/value storage shared by the preference traits.
#[derive(Default)]
struct KeyValue {
    values: Mutex<HashMap<String, String>>,
}

impl KeyValue {
    fn read(&self, key: &str) -> Option<String> {
        self.values.lock().ok()?.get(key).cloned()
    }

    fn write(&self, key: String, value: String) -> Result<(), GemServiceError> {
        let mut values = self
            .values
            .lock()
            .map_err(|_| store_error("preferences are unavailable"))?;
        values.insert(key, value);
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<(), GemServiceError> {
        let mut values = self
            .values
            .lock()
            .map_err(|_| store_error("preferences are unavailable"))?;
        values.remove(key);
        Ok(())
    }

    fn clear(&self) -> Result<(), GemServiceError> {
        let mut values = self
            .values
            .lock()
            .map_err(|_| store_error("preferences are unavailable"))?;
        values.clear();
        Ok(())
    }
}

#[derive(Default)]
struct MemoryPreferences(KeyValue);

impl GemPreferencesStore for MemoryPreferences {
    fn get(&self, key: String) -> Option<String> {
        self.0.read(&key)
    }

    fn set(&self, key: String, value: String) -> Result<(), GemServiceError> {
        self.0.write(key, value)
    }

    fn remove(&self, key: String) -> Result<(), GemServiceError> {
        self.0.delete(&key)
    }

    fn clear(&self) -> Result<(), GemServiceError> {
        self.0.clear()
    }
}

#[derive(Default)]
struct MemorySecureStore(KeyValue);

impl GemSecureStore for MemorySecureStore {
    fn get(&self, key: String) -> Result<Option<String>, GemServiceError> {
        Ok(self.0.read(&key))
    }

    fn set(&self, key: String, value: String) -> Result<(), GemServiceError> {
        self.0.write(key, value)
    }

    fn remove(&self, key: String) -> Result<(), GemServiceError> {
        self.0.delete(&key)
    }
}

/// Custom nodes added at runtime. The Core merges them with its built-in default nodes.
#[derive(Default)]
struct MemoryNodeStore {
    nodes: Mutex<HashMap<String, Vec<Node>>>,
}

#[async_trait]
impl GemNodeStore for MemoryNodeStore {
    async fn get_nodes(&self, chain: Chain) -> Result<Vec<Node>, GemServiceError> {
        let key: &str = chain.as_ref();
        let nodes = self.nodes.lock().map_err(|_| store_error("nodes are unavailable"))?;
        Ok(nodes.get(key).cloned().unwrap_or_default())
    }

    async fn add_node(&self, chain: Chain, node: Node) -> Result<(), GemServiceError> {
        let key: &str = chain.as_ref();
        let mut nodes = self.nodes.lock().map_err(|_| store_error("nodes are unavailable"))?;
        nodes.entry(key.to_string()).or_default().push(node);
        Ok(())
    }

    async fn delete_node(&self, chain: Chain, url: String) -> Result<(), GemServiceError> {
        let key: &str = chain.as_ref();
        let mut nodes = self.nodes.lock().map_err(|_| store_error("nodes are unavailable"))?;
        if let Some(list) = nodes.get_mut(key) {
            list.retain(|node| node.url != url);
        }
        Ok(())
    }
}

// ---- Public handle ------------------------------------------------------------------------

/// Price of one unit of an asset in the requested currency.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarketPrice {
    pub price: f64,
    /// Change over the last 24 hours, in percent.
    pub change_24h: f64,
}

pub(super) fn network_error(error: impl std::fmt::Display) -> BridgeError {
    BridgeError::Network(error.to_string())
}

/// Gateway to the chains' RPC nodes and to the Core's market data API.
#[derive(Clone)]
pub struct NetworkHandle {
    gateway: Arc<GemGateway>,
    nodes: Arc<GemNodeService>,
    api: Arc<GemApiClient<AlienClient>>,
}

impl PartialEq for NetworkHandle {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.gateway, &other.gateway)
    }
}

impl NetworkHandle {
    /// The Core gateway, for the transaction steps in `transfer`.
    pub(super) fn gateway(&self) -> &GemGateway {
        &self.gateway
    }

    /// Builds the gateway with the host implementations above.
    pub fn new() -> Self {
        let provider: Arc<dyn AlienProvider> = Arc::new(HttpProvider::new());
        let preferences: Arc<dyn GemPreferencesStore> = Arc::new(MemoryPreferences::default());
        let secure: Arc<dyn GemSecureStore> = Arc::new(MemorySecureStore::default());
        let node_store: Arc<dyn GemNodeStore> = Arc::new(MemoryNodeStore::default());

        let api = Arc::new(GemApiClient::new(new_alien_client(
            API_URL.to_string(),
            Arc::clone(&provider),
        )));
        let nodes = Arc::new(GemNodeService::new(node_store, Arc::clone(&preferences)));
        let gateway = Arc::new(GemGateway::new(
            provider,
            Arc::clone(&nodes),
            preferences,
            secure,
        ));
        Self { gateway, nodes, api }
    }

    /// Native coin balance of `address` on `chain`, as an integer in the chain's smallest unit.
    pub async fn native_balance(&self, chain: Chain, address: &str) -> Result<String, BridgeError> {
        let balance = self
            .gateway
            .get_balance_coin(chain, address.to_string())
            .await
            .map_err(|error| BridgeError::Network(error.to_string()))?;
        Ok(balance.balance.available.to_string())
    }

    /// Balance of `address` for a native coin or token, in the asset's smallest unit.
    pub async fn asset_balance(
        &self,
        asset: &TrackedAsset,
        address: &str,
    ) -> Result<String, BridgeError> {
        let Some(token_id) = asset.token_id.clone() else {
            return self.native_balance(asset.chain, address).await;
        };
        let balances = self
            .gateway
            .get_balance_tokens(asset.chain, address.to_string(), vec![token_id])
            .await
            .map_err(network_error)?;
        balances
            .into_iter()
            .next()
            .map(|item| item.balance.available.to_string())
            .ok_or_else(|| BridgeError::Network("node returned no token balance".to_string()))
    }

    /// Market prices of `asset_ids` in `currency` (ISO code), keyed by asset id string.
    /// Assets the API has no price for are left out.
    pub async fn market_prices(
        &self,
        asset_ids: Vec<AssetId>,
        currency: &str,
    ) -> Result<HashMap<String, MarketPrice>, BridgeError> {
        let assets = self
            .api
            .get_assets(asset_ids, Some(currency.to_string()))
            .await
            .map_err(network_error)?;
        Ok(assets
            .into_iter()
            .filter_map(|item| {
                let price = item.price?;
                Some((
                    item.asset.id.to_string(),
                    MarketPrice {
                        price: price.price,
                        change_24h: price.price_change_percentage_24h,
                    },
                ))
            })
            .collect())
    }

    /// Searches assets and tokens by name, symbol or contract.
    pub async fn search_assets(&self, query: String) -> Result<Vec<TrackedAsset>, BridgeError> {
        let results = self
            .api
            .get_search_assets(query, Vec::new())
            .await
            .map_err(network_error)?;
        Ok(results
            .into_iter()
            .map(|item| TrackedAsset::from_asset(&item.asset))
            .collect())
    }

    /// Reads a token's metadata from the chain itself (for tokens not found by search).
    pub async fn token_data(
        &self,
        chain: Chain,
        token_id: String,
    ) -> Result<TrackedAsset, BridgeError> {
        let asset = self
            .gateway
            .get_token_data(chain, token_id)
            .await
            .map_err(network_error)?;
        Ok(TrackedAsset::from_asset(&asset))
    }

    /// RPC node URLs the Core offers for `chain` (its defaults first).
    pub async fn node_urls(&self, chain: Chain) -> Result<Vec<String>, BridgeError> {
        let nodes = self
            .nodes
            .get_nodes(chain)
            .await
            .map_err(|error| BridgeError::Core(format!("{error:?}")))?;
        Ok(nodes.into_iter().map(|node| node.url).collect())
    }
}
