use polkadot_sdk::frame_system::Config;
#[cfg(feature = "runtime-benchmarks")]
use polkadot_sdk::sp_runtime::DispatchError;
use scale_info::prelude::vec::Vec;

pub trait InspectorAuthority<T: Config> {
    fn is_inspector(caller: T::AccountId) -> bool;
    fn is_quorum_reached(members_count: usize) -> bool;

    #[cfg(feature = "runtime-benchmarks")]
    fn add_inspector(valdator: T::AccountId) -> Result<(), DispatchError>;
}

pub trait InspReceiptsInterceptor {
    type Receipt;
    fn intercept(receipts: Vec<Self::Receipt>) -> Vec<Self::Receipt>;
}
