//! Sending assets with the same steps as the Core's `GemConfirmService`:
//! preload and fee rates → load → sign with the keystore → broadcast.

use std::time::Duration;

use gemstone::models::transaction::GemSignedTransaction;
use num_bigint::BigUint;
use primitives::{
    BroadcastOptions, Chain, ChainType, EVMChain, FeePriority, FeeRate, SignerInput,
    TransactionFee, TransactionInputType, TransactionLoadInput, TransactionLoadMetadata,
    TransactionPreloadInput,
};

use super::network::network_error;
use super::{BridgeError, NetworkHandle};

/// Base fee increase the Core applies on EVM chains (`BASE_FEE_INCREASE_PERCENT`).
const BASE_FEE_INCREASE_PERCENT: u32 = 100;

/// What is going to be sent: a transfer or a swap.
#[derive(Clone)]
pub struct TransferDraft {
    pub input_type: TransactionInputType,
    pub sender: String,
    pub recipient: String,
    /// Amount in the asset's smallest unit.
    pub value: BigUint,
    pub memo: Option<String>,
}

impl TransferDraft {
    pub fn chain(&self) -> Chain {
        self.input_type.get_asset().id.chain
    }
}

/// A draft with fee and chain metadata loaded from the node, ready to sign.
#[derive(Clone)]
pub struct PreparedTransfer {
    pub draft: TransferDraft,
    pub fee: TransactionFee,
    metadata: TransactionLoadMetadata,
}

impl PreparedTransfer {
    /// Network fee in the smallest unit of the fee asset.
    pub fn fee_raw(&self) -> String {
        self.fee.fee.to_string()
    }

    /// Asset id the fee is paid in.
    pub fn fee_asset_id(&self) -> String {
        self.fee.fee_asset.to_string()
    }

    /// Input for the Core's signer, built like `GemConfirmService::signer_input`.
    pub fn signer_input(&self) -> SignerInput {
        SignerInput {
            input: TransactionLoadInput {
                input_type: self.draft.input_type.clone(),
                sender_address: self.draft.sender.clone(),
                destination_address: self.draft.recipient.clone(),
                value: self.draft.value.clone(),
                gas_price: self.fee.gas_price_type.clone(),
                memo: self.draft.memo.clone(),
                is_max_value: false,
                metadata: self.metadata.clone(),
            },
            fee: self.fee.clone(),
        }
    }
}

/// Applies the Core's EVM base fee increase and picks the normal priority rate.
fn select_fee_rate(chain: Chain, rates: Vec<FeeRate>) -> Result<FeeRate, BridgeError> {
    let percent = if EVMChain::from_chain(chain).is_some() {
        BASE_FEE_INCREASE_PERCENT
    } else {
        0
    };
    let mut rates: Vec<FeeRate> = rates
        .into_iter()
        .map(|rate| {
            FeeRate::new(
                rate.priority,
                rate.gas_price_type.with_base_fee_increase(percent),
            )
        })
        .collect();
    rates.sort_by_key(|rate| match rate.priority {
        FeePriority::Normal => 0,
        FeePriority::Fast => 1,
    });
    rates
        .into_iter()
        .next()
        .ok_or_else(|| BridgeError::Network("node returned no fee rates".to_string()))
}

/// Pause between broadcasting consecutive transactions (same values as the Core).
fn broadcast_delay(chain: Chain) -> Duration {
    let milliseconds = match chain.chain_type() {
        ChainType::Ethereum | ChainType::HyperCore => 0,
        _ => 500,
    };
    Duration::from_millis(milliseconds)
}

impl NetworkHandle {
    /// Loads fee and chain metadata for a draft.
    pub async fn prepare_transfer(
        &self,
        draft: TransferDraft,
    ) -> Result<PreparedTransfer, BridgeError> {
        let chain = draft.chain();
        let preload_input = TransactionPreloadInput {
            input_type: draft.input_type.clone(),
            sender_address: draft.sender.clone(),
            destination_address: draft.recipient.clone(),
            references: Vec::new(),
        };
        let metadata = self
            .gateway()
            .get_transaction_preload(chain, preload_input)
            .await
            .map_err(network_error)?;
        let rates = self
            .gateway()
            .get_fee_rates(chain, draft.input_type.clone())
            .await
            .map_err(network_error)?;

        let has_memo = draft.memo.as_deref().is_some_and(|memo| !memo.is_empty());
        if metadata.is_memo_required() && !has_memo {
            return Err(BridgeError::Invalid(
                "Alamat tujuan mewajibkan memo / tag. Isi memo dari penerima.".to_string(),
            ));
        }

        let selected = select_fee_rate(chain, rates)?;
        let load_input = TransactionLoadInput {
            input_type: draft.input_type.clone(),
            sender_address: draft.sender.clone(),
            destination_address: draft.recipient.clone(),
            value: draft.value.clone(),
            gas_price: selected.gas_price_type.clone(),
            memo: draft.memo.clone(),
            is_max_value: false,
            metadata,
        };
        let load = self
            .gateway()
            .get_transaction_load(chain, load_input)
            .await
            .map_err(network_error)?;

        Ok(PreparedTransfer {
            draft,
            fee: load.fee,
            metadata: load.metadata,
        })
    }

    /// Broadcasts signed transactions in order and returns their hashes.
    pub async fn broadcast(
        &self,
        input_type: &TransactionInputType,
        transactions: &[GemSignedTransaction],
    ) -> Result<Vec<String>, BridgeError> {
        let chain = input_type.get_asset().id.chain;
        let skip_preflight = chain == Chain::Solana
            && matches!(
                input_type,
                TransactionInputType::Swap { .. } | TransactionInputType::Generic { .. }
            );
        let delay = broadcast_delay(chain);
        let mut hashes: Vec<String> = Vec::with_capacity(transactions.len());

        for (index, transaction) in transactions.iter().enumerate() {
            let sent = self
                .gateway()
                .transaction_broadcast(
                    chain,
                    transaction.data.clone(),
                    BroadcastOptions { skip_preflight },
                )
                .await;
            match sent {
                Ok(hash) => hashes.push(hash),
                Err(error) if hashes.is_empty() => return Err(network_error(error)),
                Err(error) => {
                    return Err(BridgeError::Invalid(format!(
                        "Sebagian transaksi sudah terkirim ({}), lalu gagal: {error}",
                        hashes.join(", ")
                    )));
                }
            }
            if index + 1 < transactions.len() && !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
        }
        Ok(hashes)
    }
}
