use super::transaction::{Transaction, TransactionOutput};
use crate::util::Saveable;
use crate::{U256, error::BtcError, sha256::Hash, util::MerkleRoot};
use serde::{Deserialize, Serialize};
use std::io::{Error as IoError, ErrorKind as IoErrorKind, Read, Result as IoResult, Write};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<Transaction>,
}
impl Block {
    pub fn new(
        header: BlockHeader,
        transactions: Vec<Transaction>,
    ) -> Self {
        Block {
            header,
            transactions,
        }
    }

    pub fn hash(&self) -> Hash {
        Hash::hash(self)
    }
    pub fn verify_transactions(
        &self,
        predicted_block_height: u64,
        utxos: &std::collections::HashMap<Hash, (bool, TransactionOutput)>,
    ) -> Result<(), BtcError> {
        if self.transactions.is_empty() {
            return Err(BtcError::InvalidTransaction);
        }
        // verify coinbase transaction
        self.verify_coinbase_transaction(predicted_block_height, utxos)?;
        for tx in self.transactions.iter().skip(1) {
            let input_value = tx.inputs.iter().try_fold(0, |acc, input| {
                let prev_output = utxos
                    .get(&input.prev_transaction_output_hash)
                    .map(|(_, output)| output)
                    .ok_or(BtcError::InvalidTransaction)?;
                if !input
                    .signature
                    .verify(&input.prev_transaction_output_hash, &prev_output.pubkey)
                {
                    return Err(BtcError::InvalidSignature);
                }
                Ok(acc + prev_output.value)
            })?;
            let output_value = tx.outputs.iter().fold(0, |acc, output| acc + output.value);
            if input_value < output_value {
                return Err(BtcError::InvalidTransaction);
            }
        }
        Ok(())
    }
    pub fn verify_coinbase_transaction(
        &self,
        predicted_block_height: u64,
        utxos: &std::collections::HashMap<Hash, (bool, TransactionOutput)>,
    ) -> Result<(), BtcError> {
        let coinbase_tx = self
            .transactions
            .first()
            .ok_or(BtcError::InvalidTransaction)?;
        if !coinbase_tx.inputs.is_empty() {
            return Err(BtcError::InvalidTransaction);
        }
        if coinbase_tx.outputs.is_empty() {
            return Err(BtcError::InvalidTransaction);
        }
        let miner_fees = self.calculate_miner_fees(utxos)?;
        let block_reward = crate::INITIAL_REWARD * 10u64.pow(8)
            / (2u64.pow((predicted_block_height / crate::HALVING_INTERVAL) as u32));
        let total_coinbase_outputs: u64 =
            coinbase_tx.outputs.iter().map(|output| output.value).sum();
        if total_coinbase_outputs != block_reward + miner_fees {
            return Err(BtcError::InvalidTransaction);
        }
        Ok(())
    }
    pub fn calculate_miner_fees(
        &self,
        utxos: &std::collections::HashMap<Hash, (bool, TransactionOutput)>,
    ) -> Result<u64, BtcError> {
        self.transactions
            .iter()
            .skip(1)
            .try_fold(0, |total_fees, tx| {
                let input_value = tx.inputs.iter().try_fold(0, |acc, input| {
                    let prev_output = utxos
                        .get(&input.prev_transaction_output_hash)
                        .map(|(_, output)| output)
                        .ok_or(BtcError::InvalidTransaction)?;
                    Ok(acc + prev_output.value)
                })?;
                let output_value = tx.outputs.iter().fold(0, |acc, output| acc + output.value);
                if input_value < output_value {
                    return Err(BtcError::InvalidTransaction);
                }
                Ok(total_fees + (input_value - output_value))
            })
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BlockHeader {
    /// Timestamp of the block
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Nonce used to mine the block
    pub nonce: u64,
    /// Hash of the previous block
    pub prev_block_hash: Hash,
    /// Merkle root of the block's transactions
    pub merkle_root: MerkleRoot,
    /// target
    pub target: U256,
}
impl BlockHeader {
    pub fn new(
        timestamp: chrono::DateTime<chrono::Utc>,
        nonce: u64,
        prev_block_hash: Hash,
        merkle_root: MerkleRoot,
        target: U256,
    ) -> Self {
        BlockHeader {
            timestamp,
            nonce,
            prev_block_hash,
            merkle_root,
            target,
        }
    }

    pub fn hash(&self) -> Hash {
        Hash::hash(self)
    }
    pub fn mine(&mut self, steps: usize) -> bool {
        // if the block already matches target, return early
        if self.hash().matches_target(self.target) {
            return true;
        }
        for _ in 0..steps {
            if let Some(new_nonce) = self.nonce.checked_add(1) {
                self.nonce = new_nonce;
            } else {
                self.nonce = 0;
                self.timestamp = chrono::Utc::now()
            }
            if self.hash().matches_target(self.target) {
                return true;
            }
        }
        false
    }
}

impl Saveable for Block {
    fn load<I: Read>(reader: I) -> IoResult<Self> {
        ciborium::de::from_reader(reader).map_err(|_| {
            IoError::new(
                IoErrorKind::InvalidData,
                "Failed to deserialize block header",
            )
        })
    }

    fn save<O: Write>(&self, writer: O) -> IoResult<()> {
        ciborium::ser::into_writer(self, writer)
            .map_err(|_| IoError::new(IoErrorKind::InvalidData, "Failed to serialize block header"))
    }
}
