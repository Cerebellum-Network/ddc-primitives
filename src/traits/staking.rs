use polkadot_sdk::frame_system::Config;
use polkadot_sdk::sp_runtime::{DispatchError, DispatchResult};

use crate::{ClusterId, NodePubKey};

pub trait StakingVisitor<T: Config> {
    fn has_activated_stake(
        node_pub_key: &NodePubKey,
        cluster_id: &ClusterId,
    ) -> Result<bool, StakingVisitorError>;

    fn has_stake(node_pub_key: &NodePubKey) -> bool;

    fn has_chilling_attempt(node_pub_key: &NodePubKey) -> Result<bool, StakingVisitorError>;

    fn stash_by_ctrl(controller: &T::AccountId) -> Result<T::AccountId, StakingVisitorError>;
}

pub trait StakerCreator<T: Config, Balance> {
    fn bond_stake_and_participate(
        stash: T::AccountId,
        controller: T::AccountId,
        node: NodePubKey,
        value: Balance,
        cluster_id: ClusterId,
    ) -> DispatchResult;

    fn bond_cluster(
        cluster_stash: T::AccountId,
        cluster_controller: T::AccountId,
        cluster_id: ClusterId,
    ) -> DispatchResult;
}

/// Moves a cluster bond between keys when a cluster's manager or reserve rotates.
pub trait ClusterBondController<T: Config, Balance> {
    /// Makes `new_controller` the controller of the bond `old_controller` controls; the stash,
    /// lock and unlocking chunks are unchanged. Does nothing when `old_controller` controls no bond.
    fn rekey_cluster_controller(
        old_controller: &T::AccountId,
        new_controller: &T::AccountId,
    ) -> DispatchResult;

    /// Moves the bond backed by `old_stash` to `new_stash`: the bonded funds are transferred and
    /// locked on `new_stash`. Returns the amount moved, zero when `old_stash` backs no bond.
    fn move_cluster_bond(
        old_stash: &T::AccountId,
        new_stash: &T::AccountId,
    ) -> Result<Balance, DispatchError>;

    /// Whether `account` controls a cluster bond.
    fn controls_cluster_bond(account: &T::AccountId) -> bool;

    /// Whether `account` is the stash of a cluster bond.
    fn backs_cluster_bond(account: &T::AccountId) -> bool;
}

pub enum StakingVisitorError {
    NodeStakeDoesNotExist,
    NodeStakeIsInBadState,
    ControllerDoesNotExist,
}
