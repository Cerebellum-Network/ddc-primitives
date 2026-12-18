#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "runtime")]
use blake2::{Blake2s256, Digest};
#[cfg(feature = "runtime")]
use codec::{Decode, Encode};
#[cfg(feature = "runtime")]
use polkadot_ckb_merkle_mountain_range::Merge;
#[cfg(feature = "runtime")]
use polkadot_sdk::frame_support::parameter_types;
#[cfg(feature = "runtime")]
use polkadot_sdk::sp_core::{crypto::KeyTypeId, hash::H160, DecodeWithMemTracking, H256};
#[cfg(feature = "runtime")]
use polkadot_sdk::sp_runtime::{
    generic,
    traits::{BlakeTwo256, IdentifyAccount, Verify},
    AccountId32, MultiSignature, OpaqueExtrinsic, Perquintill, RuntimeDebug,
};
#[cfg(feature = "runtime")]
use polkadot_sdk::sp_std::collections::btree_set::BTreeSet;
#[cfg(feature = "runtime")]
use scale_info::{
    prelude::{format, string::String, vec::Vec},
    TypeInfo,
};
#[cfg(feature = "runtime")]
use serde::{Deserialize, Serialize};
pub mod contracts;
#[cfg(feature = "runtime")]
pub mod traits;
#[cfg(feature = "runtime")]
use polkadot_sdk::sp_std::str::FromStr;
#[cfg(feature = "runtime")]
pub mod ocw_cluster_queue;

#[cfg(feature = "runtime")]
parameter_types! {
    pub MaxHostLen: u8 = 255;
    pub MaxDomainLen: u8 = 255;
}

/// An index to a block.
pub type BlockNumber = u32;
/// Alias to 512-bit hash when used in the context of a transaction signature on the chain.
#[cfg(feature = "runtime")]
pub type Signature = MultiSignature;
/// Some way of identifying an account on the chain. We intentionally make it equivalent
/// to the public key of our transaction signing scheme.
#[cfg(feature = "runtime")]
pub type AccountId = <<Signature as Verify>::Signer as IdentifyAccount>::AccountId;
/// The type for looking up accounts. We don't expect more than 4 billion of them.
#[cfg(feature = "runtime")]
pub type AccountIndex = u32;
/// Balance of an account.
#[cfg(feature = "runtime")]
pub type Balance = u128;
/// Type used for expressing timestamp.
#[cfg(feature = "runtime")]
pub type Moment = u64;
/// Index of a transaction in the chain.
#[cfg(feature = "runtime")]
pub type Nonce = u32;
/// A hash of some data used by the chain.
#[cfg(feature = "runtime")]
pub type Hash = polkadot_sdk::sp_core::H256;
/// A timestamp: milliseconds since the unix epoch.
/// `u64` is enough to represent a duration of half a billion years, when the
/// time scale is milliseconds.
#[cfg(feature = "runtime")]
pub type Timestamp = u64;
/// Digest item type.
#[cfg(feature = "runtime")]
pub type DigestItem = generic::DigestItem;
/// Header type.
#[cfg(feature = "runtime")]
pub type Header = generic::Header<BlockNumber, BlakeTwo256>;
/// Block type.
#[cfg(feature = "runtime")]
pub type Block = generic::Block<Header, OpaqueExtrinsic>;
/// Block ID.
#[cfg(feature = "runtime")]
pub type BlockId = generic::BlockId<Block>;
#[cfg(feature = "runtime")]
pub const MILLICENTS: u128 = 100_000;
#[cfg(feature = "runtime")]
pub const CENTS: u128 = 1_000 * MILLICENTS; // assume this is worth about a cent.
#[cfg(feature = "runtime")]
pub const DOLLARS: u128 = 100 * CENTS;
#[cfg(feature = "runtime")]
pub type ClusterId = H160;
#[cfg(feature = "runtime")]
pub type PaymentEra = u32;
#[cfg(feature = "runtime")]
pub type EhdEra = u32;
#[cfg(feature = "runtime")]
pub type TcaEra = u32;
#[cfg(feature = "runtime")]
pub type BucketId = u64;
#[cfg(feature = "runtime")]
pub type ClusterNodesCount = u16;
#[cfg(feature = "runtime")]
pub type StorageNodePubKey = AccountId32;
/// Hash of verified or unverified delta usage of a bucket or a node.
#[cfg(feature = "runtime")]
pub type DeltaUsageHash = H256;
/// Hash of usage that a customer is supposed to be charged for, or a provider supposed to be
/// rewarded for. Includes the current usage and verified delta usage.
#[cfg(feature = "runtime")]
pub type PayableUsageHash = H256;
/// Selective hash of sensitive information for payouts.
#[cfg(feature = "runtime")]
pub type Fingerprint = H256;
/// Length of a CID of a raw DDC piece: the 4-byte prefix and a 32-byte BLAKE3 digest.
#[cfg(feature = "runtime")]
pub const CERE_RAW_CID_LEN: usize = 36;
/// CID of an inspection receipt stored in DDC as a raw piece.
#[cfg(feature = "runtime")]
pub type InspReceiptCid = [u8; CERE_RAW_CID_LEN];
/// CID of an era's EHD document stored in DDC as a raw piece.
#[cfg(feature = "runtime")]
pub type EhdCid = [u8; CERE_RAW_CID_LEN];
/// CIDv1 prefix of a raw DDC piece: version 1, Cere's raw content type, BLAKE3 multihash,
/// 32-byte digest. The codec is Cere's own, not IPLD's raw codec.
#[cfg(feature = "runtime")]
pub const CERE_RAW_CID_PREFIX: [u8; 4] = [0x01, 0x02, 0x1e, 0x20];

#[cfg(feature = "runtime")]
pub type BatchIndex = u16;
#[cfg(feature = "runtime")]
pub const AVG_SECONDS_MONTH: i64 = 2630016; // 30.44 * 24.0 * 3600.0;

#[cfg(feature = "runtime")]
pub struct MergeMMRHash;
#[cfg(feature = "runtime")]
impl Merge for MergeMMRHash {
    type Item = H256;
    fn merge(
        lhs: &Self::Item, // Left side of tree
        rhs: &Self::Item, // Right side of tree
    ) -> Result<Self::Item, polkadot_ckb_merkle_mountain_range::Error> {
        let mut hasher = Blake2s256::new();

        hasher.update(lhs.0.as_slice());
        hasher.update(rhs.0.as_slice());
        let hash = hasher.finalize();

        Ok(H256::from_slice(hash.as_slice()))
    }
}

// ClusterParams includes Governance non-sensetive parameters only
#[cfg(feature = "runtime")]
#[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
#[derive(Clone, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo, PartialEq)]
pub struct ClusterParams<AccountId> {
    pub node_provider_auth_contract: Option<AccountId>,
    pub erasure_coding_required: u32,
    pub erasure_coding_total: u32,
    pub replication_total: u32,
}

#[cfg(feature = "runtime")]
#[cfg(feature = "std")]
impl<AccountId> Default for ClusterParams<AccountId> {
    fn default() -> Self {
        ClusterParams {
            node_provider_auth_contract: None,
            erasure_coding_required: 0,
            erasure_coding_total: 0,
            replication_total: 0,
        }
    }
}

// ClusterProtocolParams includes Governance sensitive parameters
#[cfg(feature = "runtime")]
#[derive(
    Clone,
    Encode,
    Decode,
    DecodeWithMemTracking,
    RuntimeDebug,
    TypeInfo,
    PartialEq,
    Default,
    Serialize,
    Deserialize,
)]
#[cfg(feature = "runtime")]
#[scale_info(skip_type_params(Balance, BlockNumber, T))]
pub struct ClusterProtocolParams<Balance, BlockNumber, AccountId> {
    pub treasury_share: Perquintill,
    pub validators_share: Perquintill,
    pub cluster_reserve_share: Perquintill,
    pub storage_bond_size: Balance,
    pub storage_chill_delay: BlockNumber,
    pub storage_unbonding_delay: BlockNumber,
    pub cost_per_mb_stored: u128,
    pub cost_per_mb_streamed: u128,
    pub cost_per_put_request: u128,
    pub cost_per_get_request: u128,
    pub cost_per_gpu_unit: u128,
    pub cost_per_cpu_unit: u128,
    pub cost_per_ram_unit: u128,
    pub customer_deposit_contract: AccountId,
}

#[cfg(feature = "runtime")]
#[derive(Clone, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo, PartialEq)]
pub struct ClusterPricingParams {
    pub cost_per_mb_stored: u128,
    pub cost_per_mb_streamed: u128,
    pub cost_per_put_request: u128,
    pub cost_per_get_request: u128,
    pub cost_per_gpu_unit: u128,
    pub cost_per_cpu_unit: u128,
    pub cost_per_ram_unit: u128,
}

#[cfg(feature = "runtime")]
#[derive(Clone, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo, PartialEq)]
pub struct ClusterFeesParams {
    pub treasury_share: Perquintill,
    pub validators_share: Perquintill,
    pub cluster_reserve_share: Perquintill,
}

#[cfg(feature = "runtime")]
#[derive(Clone, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo, PartialEq)]
pub struct ClusterBondingParams<BlockNumber> {
    pub storage_bond_size: u128,
    pub storage_chill_delay: BlockNumber,
    pub storage_unbonding_delay: BlockNumber,
}

#[cfg(feature = "runtime")]
#[derive(
    Debug,
    Serialize,
    Deserialize,
    Clone,
    Ord,
    PartialOrd,
    PartialEq,
    Eq,
    Encode,
    Decode,
    DecodeWithMemTracking,
    TypeInfo,
)]
#[cfg(feature = "runtime")]
pub struct AggregatorInfo {
    pub node_pub_key: NodePubKey,
    pub node_params: StorageNodeParams,
}

// The `StoragePubKey` is the only variant of DDC node key. This enum should be replaced with
// trait-bounded type.
#[cfg(feature = "runtime")]
#[derive(
    Debug,
    Serialize,
    DecodeWithMemTracking,
    Deserialize,
    Clone,
    Ord,
    PartialOrd,
    PartialEq,
    Eq,
    Encode,
    Decode,
    TypeInfo,
)]
#[cfg(feature = "runtime")]
pub enum NodePubKey {
    StoragePubKey(StorageNodePubKey),
}

#[cfg(feature = "runtime")]
impl From<NodePubKey> for String {
    fn from(node_key: NodePubKey) -> Self {
        match node_key {
            NodePubKey::StoragePubKey(pub_key) => format!("0x{}", hex::encode(pub_key)),
        }
    }
}

#[cfg(feature = "runtime")]
impl TryFrom<String> for NodePubKey {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if !value.starts_with("0x") || value.len() != 66 {
            return Err("NodePubKey must be a 32-byte hex string started with '0x'");
        }

        let hex_str = &value[2..]; // skip '0x'
        let hex_bytes = match hex::decode(hex_str) {
            Ok(bytes) => bytes,
            Err(_) => return Err("NodePubKey must be a valid hex string"),
        };
        if hex_bytes.len() != 32 {
            return Err("NodePubKey must be 32 chars in length");
        }
        let mut pub_key = [0u8; 32];
        pub_key.copy_from_slice(&hex_bytes[..32]);

        Ok(NodePubKey::StoragePubKey(AccountId32::from(pub_key)))
    }
}

#[cfg(feature = "runtime")]
impl TryFrom<&[u8]> for NodePubKey {
    type Error = &'static str;
    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        if bytes.len() != 32 {
            return Err("NodePubKey must be exactly 32 bytes");
        }
        let mut arr = [0u8; 32];
        arr.copy_from_slice(bytes);
        Ok(NodePubKey::StoragePubKey(AccountId32::new(arr)))
    }
}

#[cfg(feature = "runtime")]
impl TryFrom<Vec<u8>> for NodePubKey {
    type Error = &'static str;
    fn try_from(bytes: Vec<u8>) -> Result<Self, Self::Error> {
        Self::try_from(bytes.as_slice())
    }
}

#[cfg(feature = "runtime")]
impl From<NodePubKey> for Vec<u8> {
    fn from(node_key: NodePubKey) -> Self {
        match node_key {
            NodePubKey::StoragePubKey(account_id) => {
                let bytes: &[u8] = account_id.as_ref();
                bytes.to_vec()
            }
        }
    }
}

#[cfg(feature = "runtime")]
impl AsRef<[u8]> for NodePubKey {
    fn as_ref(&self) -> &[u8] {
        match self {
            NodePubKey::StoragePubKey(account_id) => account_id.as_ref(),
        }
    }
}

#[cfg(feature = "runtime")]
#[derive(Clone, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo, PartialEq)]
pub enum NodeType {
    Storage = 1,
}

#[cfg(feature = "runtime")]
impl From<NodeType> for u8 {
    fn from(node_type: NodeType) -> Self {
        match node_type {
            NodeType::Storage => 1,
        }
    }
}

#[cfg(feature = "runtime")]
impl TryFrom<u8> for NodeType {
    type Error = ();
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(NodeType::Storage),
            _ => Err(()),
        }
    }
}

/// The type for keeping account id in hexadecimal notation (prefixed with '0x')
#[cfg(feature = "runtime")]
#[derive(
    Debug,
    Serialize,
    Deserialize,
    Hash,
    Clone,
    Ord,
    PartialOrd,
    PartialEq,
    Eq,
    Encode,
    Decode,
    DecodeWithMemTracking,
)]
#[cfg(feature = "runtime")]
pub struct AccountId32Hex {
    pub id: [u8; 32],
}

#[cfg(feature = "runtime")]
impl TryFrom<String> for AccountId32Hex {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if !value.starts_with("0x") || value.len() != 66 {
            return Err("NodePubKey must be a 32-byte hex string started with '0x'");
        }

        let hex_str = &value[2..]; // skip '0x'
        let hex_bytes = match hex::decode(hex_str) {
            Ok(bytes) => bytes,
            Err(_) => return Err("NodePubKey must be a valid hex string"),
        };
        if hex_bytes.len() != 32 {
            return Err("NodePubKey must be 32 chars in length");
        }
        let mut acc_id = [0u8; 32];
        acc_id.copy_from_slice(&hex_bytes[..32]);

        Ok(AccountId32Hex { id: acc_id })
    }
}

#[cfg(feature = "runtime")]
impl From<AccountId32Hex> for String {
    fn from(value: AccountId32Hex) -> Self {
        format!("0x{}", hex::encode(value.id.encode()))
    }
}

#[cfg(feature = "runtime")]
impl TryFrom<&str> for AccountId32Hex {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        AccountId32Hex::try_from(String::from(value))
    }
}

#[cfg(feature = "runtime")]
impl From<AccountId32Hex> for AccountId32 {
    fn from(val: AccountId32Hex) -> Self {
        AccountId32::from(val.id)
    }
}

#[cfg(feature = "runtime")]
#[derive(
    Debug,
    Serialize,
    Deserialize,
    Clone,
    DecodeWithMemTracking,
    Hash,
    Ord,
    PartialOrd,
    PartialEq,
    Eq,
    Encode,
    Decode,
    TypeInfo,
)]
#[cfg(feature = "runtime")]
pub enum StorageNodeMode {
    /// DDC Storage node operates with enabled caching in RAM and stores data in Hard Drive
    Full = 1,
    /// DDC Storage node operates with disabled caching in RAM and stores data in Hard Drive
    Storage = 2,
    /// DDC Storage node operates with enabled caching in RAM and doesn't store data in Hard Drive
    Cache = 3,
    /// Compute Node operates with CPU, GPU and RAM resources only
    Compute = 4,
}

#[cfg(feature = "runtime")]
#[derive(
    Debug,
    Serialize,
    Deserialize,
    Clone,
    DecodeWithMemTracking,
    Hash,
    Ord,
    PartialOrd,
    PartialEq,
    Eq,
    Encode,
    Decode,
    TypeInfo,
)]
#[cfg(feature = "runtime")]
pub struct StorageNodeParams {
    pub mode: StorageNodeMode,
    pub host: Vec<u8>,
    pub http_port: u16,
    pub grpc_port: u16,
    pub p2p_port: u16,
}

#[cfg(feature = "runtime")]
#[cfg(feature = "std")]
impl Default for StorageNodeParams {
    fn default() -> Self {
        StorageNodeParams {
            mode: StorageNodeMode::Full,
            host: Default::default(),
            http_port: Default::default(),
            grpc_port: Default::default(),
            p2p_port: Default::default(),
        }
    }
}

// Params fields are always coming from extrinsic input
#[cfg(feature = "runtime")]
#[derive(Clone, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo, PartialEq)]
pub enum NodeParams {
    StorageParams(StorageNodeParams),
}

/// DDC cluster status
#[cfg(feature = "runtime")]
#[derive(
    Clone,
    Encode,
    Decode,
    DecodeWithMemTracking,
    RuntimeDebug,
    TypeInfo,
    PartialEq,
    Serialize,
    Deserialize,
)]
#[cfg(feature = "runtime")]
pub enum ClusterStatus {
    Unbonded,
    Bonded,
    Activated,
    Unbonding,
}

/// DDC node kind added to DDC cluster
#[cfg(feature = "runtime")]
#[derive(
    Clone,
    Encode,
    Decode,
    DecodeWithMemTracking,
    RuntimeDebug,
    TypeInfo,
    PartialEq,
    Serialize,
    Deserialize,
)]
#[cfg(feature = "runtime")]
pub enum ClusterNodeKind {
    Genesis,
    External,
}

/// DDC node status in to DDC cluster. Every node added to a cluster is
/// `ValidationSucceeded`; the other two variants are kept so records holding them
/// still decode.
#[cfg(feature = "runtime")]
#[derive(
    Clone,
    Encode,
    Decode,
    DecodeWithMemTracking,
    RuntimeDebug,
    TypeInfo,
    PartialEq,
    Serialize,
    Deserialize,
)]
#[cfg(feature = "runtime")]
pub enum ClusterNodeStatus {
    AwaitsValidation,
    ValidationSucceeded,
    ValidationFailed,
}

#[cfg(feature = "runtime")]
#[derive(Clone, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo, PartialEq)]
pub struct ClusterNodeState<BlockNumber> {
    pub kind: ClusterNodeKind,
    pub status: ClusterNodeStatus,
    pub added_at: BlockNumber,
}

#[cfg(feature = "runtime")]
#[derive(
    Clone, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo, PartialEq, Default,
)]
#[cfg(feature = "runtime")]
pub struct ClusterNodesStats {
    pub await_validation: ClusterNodesCount,
    pub validation_succeeded: ClusterNodesCount,
    pub validation_failed: ClusterNodesCount,
}

/// Stores charge in tokens(units) of customer
#[cfg(feature = "runtime")]
#[derive(
    PartialEq, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo, Default, Clone,
)]
#[cfg(feature = "runtime")]
pub struct CustomerCharge {
    pub transfer: u128, // charge in tokens for transferred bytes
    pub storage: u128,  // charge in tokens for stored bytes
    pub puts: u128,     // charge in tokens for number of puts
    pub gets: u128,     // charge in tokens for number of gets
    pub compute: u128,  // charge in tokens for compute
}

/// Stores reward in tokens(units) of node provider
#[cfg(feature = "runtime")]
#[derive(
    PartialEq, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo, Default, Clone,
)]
#[cfg(feature = "runtime")]
pub struct ProviderReward {
    pub transfer: u128, // reward in tokens for transferred bytes
    pub storage: u128,  // reward in tokens for stored bytes
    pub puts: u128,     // reward in tokens for number of puts
    pub gets: u128,     // reward in tokens for number of gets
    pub compute: u128,  // reward in tokens for compute
}

#[cfg(feature = "runtime")]
#[derive(
    Clone, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo, PartialEq, Default,
)]
#[cfg(feature = "runtime")]
pub struct MMRProof {
    pub proof: Vec<DeltaUsageHash>,
}

#[cfg(feature = "runtime")]
#[derive(Debug, PartialEq)]
pub enum NodeRepositoryError {
    StorageNodeAlreadyExists,
    StorageNodeDoesNotExist,
}

#[cfg(feature = "runtime")]
#[derive(Debug, PartialEq)]
pub enum PayoutError {
    PayoutReceiptDoesNotExist,
    InvalidPayoutReceiptParams,
}

#[cfg(feature = "runtime")]
#[derive(Clone, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo, PartialEq)]
// don't remove or change numbers, if needed add a new state to the end with new number
// DAC uses the state value for integration!
// The numbering was reset once, when NotInitialized (1) was removed: the runtime and
// ddc-node's reader of these numbers changed in the same release, and every stored
// receipt was cleared at that upgrade.
pub enum PayoutState {
    Initialized = 1,
    ChargingCustomers = 2,
    CustomersChargedWithFees = 3,
    RewardingProviders = 4,
    ProvidersRewarded = 5,
    Finalized = 6,
}

#[cfg(feature = "runtime")]
#[derive(PartialEq, Eq, Clone, Encode, Decode, DecodeWithMemTracking, RuntimeDebug, TypeInfo)]
pub struct BucketParams {
    pub is_public: bool,
}

#[cfg(feature = "runtime")]
pub const DAC_VERIFICATION_KEY_TYPE: KeyTypeId = KeyTypeId(*b"cer!");

#[cfg(feature = "runtime")]
pub mod sr25519 {
    mod app_sr25519 {
        use polkadot_sdk::sp_application_crypto::{app_crypto, sr25519};

        use crate::DAC_VERIFICATION_KEY_TYPE;

        app_crypto!(sr25519, DAC_VERIFICATION_KEY_TYPE);
    }

    polkadot_sdk::sp_application_crypto::with_pair! {
        pub type AuthorityPair = app_sr25519::Pair;
    }
    pub type AuthoritySignature = app_sr25519::Signature;
    pub type AuthorityId = app_sr25519::Public;
}

#[cfg(feature = "runtime")]
pub mod crypto {
    use polkadot_sdk::sp_core::sr25519::Signature as Sr25519Signature;
    use polkadot_sdk::sp_runtime::{
        app_crypto::{app_crypto, sr25519},
        traits::Verify,
        MultiSignature, MultiSigner,
    };

    use crate::DAC_VERIFICATION_KEY_TYPE;

    app_crypto!(sr25519, DAC_VERIFICATION_KEY_TYPE);
    pub struct OffchainIdentifierId;
    impl polkadot_sdk::frame_system::offchain::AppCrypto<MultiSigner, MultiSignature>
        for OffchainIdentifierId
    {
        type RuntimeAppPublic = Public;
        type GenericSignature = polkadot_sdk::sp_core::sr25519::Signature;
        type GenericPublic = polkadot_sdk::sp_core::sr25519::Public;
    }

    // implemented for mock runtime in test
    impl
        polkadot_sdk::frame_system::offchain::AppCrypto<
            <Sr25519Signature as Verify>::Signer,
            Sr25519Signature,
        > for OffchainIdentifierId
    {
        type RuntimeAppPublic = Public;
        type GenericSignature = polkadot_sdk::sp_core::sr25519::Signature;
        type GenericPublic = polkadot_sdk::sp_core::sr25519::Public;
    }
}

#[cfg(feature = "runtime")]
pub struct PayoutReceiptParams {
    pub cluster_id: ClusterId,
    pub era: EhdEra,
    pub state: PayoutState,
    pub fingerprint: Fingerprint,
    pub total_collected_charges: u128,
    pub total_distributed_rewards: u128,
    pub total_settled_fees: u128,
    pub charging_max_batch_index: BatchIndex,
    pub charging_processed_batches: Vec<BatchIndex>,
    pub rewarding_max_batch_index: BatchIndex,
    pub rewarding_processed_batches: Vec<BatchIndex>,
}

#[cfg(feature = "runtime")]
pub struct PayoutFingerprintParams<AccountId> {
    pub cluster_id: ClusterId,
    pub era: EhdEra,
    pub insp_receipt_cid: InspReceiptCid,
    pub ehd_cid: EhdCid,
    pub payers_merkle_root: PayableUsageHash,
    pub payees_merkle_root: PayableUsageHash,
    pub validators: BTreeSet<AccountId>,
}

#[cfg(feature = "runtime")]
#[allow(unused)]
#[derive(
    Debug, Serialize, Deserialize, Clone, Encode, Decode, DecodeWithMemTracking, TypeInfo, PartialEq,
)]
#[cfg(feature = "runtime")]
pub enum AggregateKey {
    NodeAggregateKey(NodePubKey),
    BucketAggregateKey(BucketId),
    BucketSubAggregateKey(BucketId, NodePubKey),
}

#[cfg(feature = "runtime")]
pub fn try_hex_from_string(value: String) -> Result<H256, &'static str> {
    if !value.starts_with("0x") || value.len() != 66 {
        return Err("Input must be a 32-byte hex string started with '0x'");
    }

    let hex_str = &value[2..]; // skip '0x'
    let hex_bytes = match hex::decode(hex_str) {
        Ok(bytes) => bytes,
        Err(_) => return Err("Input must be a valid hex string"),
    };
    if hex_bytes.len() != 32 {
        return Err("Input must be 32 chars in length");
    }
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&hex_bytes[..32]);

    Ok(H256::from(hash))
}

#[cfg(feature = "runtime")]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_payout_state_encodes_as_its_declared_number() {
        let states = [
            (PayoutState::Initialized, 1u8),
            (PayoutState::ChargingCustomers, 2),
            (PayoutState::CustomersChargedWithFees, 3),
            (PayoutState::RewardingProviders, 4),
            (PayoutState::ProvidersRewarded, 5),
            (PayoutState::Finalized, 6),
        ];
        for (state, number) in states {
            assert_eq!(state.encode(), vec![number], "{state:?}");
            assert_eq!(PayoutState::decode(&mut &[number][..]), Ok(state));
        }
    }

    #[test]
    fn no_payout_state_decodes_outside_one_to_six() {
        for number in [0u8, 7] {
            assert!(PayoutState::decode(&mut &[number][..]).is_err(), "{number}");
        }
    }
}
