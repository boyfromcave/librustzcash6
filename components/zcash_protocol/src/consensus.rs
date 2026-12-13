//! Consensus logic and parameters.

use core::cmp::{Ord, Ordering};
use core::convert::TryFrom;
use core::fmt;
use core::num::TryFromIntError;
use core::ops::{Add, Bound, RangeBounds, Sub};

#[cfg(feature = "std")]
use memuse::DynamicUsage;

use crate::constants::{mainnet, regtest, testnet};

/// A wrapper type representing blockchain heights.
///
/// Safe conversion from various integer types, as well as addition and subtraction, are provided.
/// Subtraction of block heights, and of deltas to block heights, are always saturating.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockHeight(u32);

#[cfg(feature = "std")]
memuse::impl_no_dynamic_usage!(BlockHeight);

/// The height of the genesis block on a network.
pub const H0: BlockHeight = BlockHeight(0);

impl BlockHeight {
    pub const fn from_u32(v: u32) -> BlockHeight {
        BlockHeight(v)
    }

    /// Subtracts the provided value from this height, returning [`H0`] if this would result in
    /// underflow of the wrapped `u32`.
    pub fn saturating_sub(self, v: u32) -> BlockHeight {
        BlockHeight(self.0.saturating_sub(v))
    }
}

impl fmt::Display for BlockHeight {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl Ord for BlockHeight {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl PartialOrd for BlockHeight {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl From<u32> for BlockHeight {
    fn from(value: u32) -> Self {
        BlockHeight(value)
    }
}

impl From<BlockHeight> for u32 {
    fn from(value: BlockHeight) -> u32 {
        value.0
    }
}

impl TryFrom<u64> for BlockHeight {
    type Error = core::num::TryFromIntError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        u32::try_from(value).map(BlockHeight)
    }
}

impl From<BlockHeight> for u64 {
    fn from(value: BlockHeight) -> u64 {
        value.0 as u64
    }
}

impl TryFrom<i32> for BlockHeight {
    type Error = core::num::TryFromIntError;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        u32::try_from(value).map(BlockHeight)
    }
}

impl TryFrom<i64> for BlockHeight {
    type Error = core::num::TryFromIntError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        u32::try_from(value).map(BlockHeight)
    }
}

impl From<BlockHeight> for i64 {
    fn from(value: BlockHeight) -> i64 {
        value.0 as i64
    }
}

impl Add<u32> for BlockHeight {
    type Output = Self;

    fn add(self, other: u32) -> Self {
        BlockHeight(self.0.saturating_add(other))
    }
}

impl Sub<u32> for BlockHeight {
    type Output = Self;

    fn sub(self, other: u32) -> Self {
        BlockHeight(self.0.saturating_sub(other))
    }
}

impl Sub<BlockHeight> for BlockHeight {
    type Output = u32;

    fn sub(self, other: BlockHeight) -> u32 {
        self.0.saturating_sub(other.0)
    }
}

/// A wrapper type the index of a transaction within a block.
///
/// Safe conversion from various integer types are provided.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TxIndex(u16);

impl From<TxIndex> for u16 {
    fn from(value: TxIndex) -> Self {
        value.0
    }
}

impl From<TxIndex> for u32 {
    fn from(value: TxIndex) -> Self {
        value.0.into()
    }
}

impl From<TxIndex> for u64 {
    fn from(value: TxIndex) -> Self {
        value.0.into()
    }
}

impl From<u16> for TxIndex {
    fn from(value: u16) -> Self {
        TxIndex(value)
    }
}

impl TryFrom<u32> for TxIndex {
    type Error = TryFromIntError;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Ok(TxIndex(u16::try_from(value)?))
    }
}

impl TryFrom<u64> for TxIndex {
    type Error = TryFromIntError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        Ok(TxIndex(u16::try_from(value)?))
    }
}

impl TryFrom<usize> for TxIndex {
    type Error = TryFromIntError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        Ok(TxIndex(u16::try_from(value)?))
    }
}

#[cfg(feature = "std")]
memuse::impl_no_dynamic_usage!(TxIndex);

/// The enumeration of known Zcash network types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NetworkType {
    /// Zcash Mainnet.
    Main,
    /// Zcash Testnet.
    Test,
    /// Private integration / regression testing, used in `zcashd`.
    ///
    /// For some address types there is no distinction between test and regtest encodings;
    /// those will always be parsed as `Network::Test`.
    Regtest,
}

#[cfg(feature = "std")]
memuse::impl_no_dynamic_usage!(NetworkType);

pub(crate) mod private {
    pub trait Sealed {}
}

/// Constants associated with a given Zcash network.
pub trait NetworkConstants: private::Sealed + Clone {
    /// The coin type for ZEC, as defined by [SLIP 44].
    ///
    /// [SLIP 44]: https://github.com/satoshilabs/slips/blob/master/slip-0044.md
    fn coin_type(&self) -> u32;

    /// Returns the human-readable prefix for Bech32-encoded Sapling extended spending keys
    /// for the network to which this NetworkConstants value applies.
    ///
    /// Defined in [ZIP 32].
    ///
    /// [ZIP 32]: https://github.com/zcash/zips/blob/main/zips/zip-0032.rst
    fn hrp_sapling_extended_spending_key(&self) -> &'static str;

    /// Returns the human-readable prefix for Bech32-encoded Sapling extended full
    /// viewing keys for the network to which this NetworkConstants value applies.
    ///
    /// Defined in [ZIP 32].
    ///
    /// [ZIP 32]: https://github.com/zcash/zips/blob/master/zip-0032.rst
    fn hrp_sapling_extended_full_viewing_key(&self) -> &'static str;

    /// Returns the Bech32-encoded human-readable prefix for Sapling payment addresses
    /// for the network to which this NetworkConstants value applies.
    ///
    /// Defined in section 5.6.4 of the [Zcash Protocol Specification].
    ///
    /// [Zcash Protocol Specification]: https://github.com/zcash/zips/blob/main/rendered/protocol/protocol.pdf
    fn hrp_sapling_payment_address(&self) -> &'static str;

    /// Returns the human-readable prefix for Base58Check-encoded Sprout
    /// payment addresses for the network to which this NetworkConstants value
    /// applies.
    ///
    /// Defined in the [Zcash Protocol Specification section 5.6.3][sproutpaymentaddrencoding].
    ///
    /// [sproutpaymentaddrencoding]: https://zips.z.cash/protocol/protocol.pdf#sproutpaymentaddrencoding
    fn b58_sprout_address_prefix(&self) -> [u8; 2];

    /// Returns the human-readable prefix for Base58Check-encoded transparent
    /// pay-to-public-key-hash payment addresses for the network to which this NetworkConstants value
    /// applies.
    fn b58_pubkey_address_prefix(&self) -> [u8; 2];

    /// Returns the human-readable prefix for Base58Check-encoded transparent secret key for the
    /// network to which this NetworkConstants value applies.
    fn b58_secret_key_prefix(&self) -> [u8; 1];

    /// Returns the human-readable prefix for Base58Check-encoded transparent pay-to-script-hash
    /// payment addresses for the network to which this NetworkConstants value applies.
    fn b58_script_address_prefix(&self) -> [u8; 2];

    /// Returns the Bech32-encoded human-readable prefix for TEX addresses, for the
    /// network to which this `NetworkConstants` value applies.
    ///
    /// Defined in [ZIP 320].
    ///
    /// [ZIP 320]: https://zips.z.cash/zip-0320
    fn hrp_tex_address(&self) -> &'static str;

    /// The HRP for a Bech32m-encoded mainnet Unified Address.
    ///
    /// Defined in [ZIP 316][zip-0316].
    ///
    /// [zip-0316]: https://zips.z.cash/zip-0316
    fn hrp_unified_address(&self) -> &'static str;

    /// The HRP for a Bech32m-encoded mainnet Unified FVK.
    ///
    /// Defined in [ZIP 316][zip-0316].
    ///
    /// [zip-0316]: https://zips.z.cash/zip-0316
    fn hrp_unified_fvk(&self) -> &'static str;

    /// The HRP for a Bech32m-encoded mainnet Unified IVK.
    ///
    /// Defined in [ZIP 316][zip-0316].
    ///
    /// [zip-0316]: https://zips.z.cash/zip-0316
    fn hrp_unified_ivk(&self) -> &'static str;
}

impl private::Sealed for NetworkType {}

impl NetworkConstants for NetworkType {
    fn coin_type(&self) -> u32 {
        match self {
            NetworkType::Main => mainnet::COIN_TYPE,
            NetworkType::Test => testnet::COIN_TYPE,
            NetworkType::Regtest => regtest::COIN_TYPE,
        }
    }

    fn hrp_sapling_extended_spending_key(&self) -> &'static str {
        match self {
            NetworkType::Main => mainnet::HRP_SAPLING_EXTENDED_SPENDING_KEY,
            NetworkType::Test => testnet::HRP_SAPLING_EXTENDED_SPENDING_KEY,
            NetworkType::Regtest => regtest::HRP_SAPLING_EXTENDED_SPENDING_KEY,
        }
    }

    fn hrp_sapling_extended_full_viewing_key(&self) -> &'static str {
        match self {
            NetworkType::Main => mainnet::HRP_SAPLING_EXTENDED_FULL_VIEWING_KEY,
            NetworkType::Test => testnet::HRP_SAPLING_EXTENDED_FULL_VIEWING_KEY,
            NetworkType::Regtest => regtest::HRP_SAPLING_EXTENDED_FULL_VIEWING_KEY,
        }
    }

    fn hrp_sapling_payment_address(&self) -> &'static str {
        match self {
            NetworkType::Main => mainnet::HRP_SAPLING_PAYMENT_ADDRESS,
            NetworkType::Test => testnet::HRP_SAPLING_PAYMENT_ADDRESS,
            NetworkType::Regtest => regtest::HRP_SAPLING_PAYMENT_ADDRESS,
        }
    }

    fn b58_sprout_address_prefix(&self) -> [u8; 2] {
        match self {
            NetworkType::Main => mainnet::B58_SPROUT_ADDRESS_PREFIX,
            NetworkType::Test => testnet::B58_SPROUT_ADDRESS_PREFIX,
            NetworkType::Regtest => regtest::B58_SPROUT_ADDRESS_PREFIX,
        }
    }

    fn b58_pubkey_address_prefix(&self) -> [u8; 2] {
        match self {
            NetworkType::Main => mainnet::B58_PUBKEY_ADDRESS_PREFIX,
            NetworkType::Test => testnet::B58_PUBKEY_ADDRESS_PREFIX,
            NetworkType::Regtest => regtest::B58_PUBKEY_ADDRESS_PREFIX,
        }
    }

    fn b58_secret_key_prefix(&self) -> [u8; 1] {
        match self {
            NetworkType::Main => mainnet::B58_SECRET_KEY_PREFIX,
            NetworkType::Test => testnet::B58_SECRET_KEY_PREFIX,
            NetworkType::Regtest => regtest::B58_SECRET_KEY_PREFIX,
        }
    }

    fn b58_script_address_prefix(&self) -> [u8; 2] {
        match self {
            NetworkType::Main => mainnet::B58_SCRIPT_ADDRESS_PREFIX,
            NetworkType::Test => testnet::B58_SCRIPT_ADDRESS_PREFIX,
            NetworkType::Regtest => regtest::B58_SCRIPT_ADDRESS_PREFIX,
        }
    }

    fn hrp_tex_address(&self) -> &'static str {
        match self {
            NetworkType::Main => mainnet::HRP_TEX_ADDRESS,
            NetworkType::Test => testnet::HRP_TEX_ADDRESS,
            NetworkType::Regtest => regtest::HRP_TEX_ADDRESS,
        }
    }

    fn hrp_unified_address(&self) -> &'static str {
        match self {
            NetworkType::Main => mainnet::HRP_UNIFIED_ADDRESS,
            NetworkType::Test => testnet::HRP_UNIFIED_ADDRESS,
            NetworkType::Regtest => regtest::HRP_UNIFIED_ADDRESS,
        }
    }

    fn hrp_unified_fvk(&self) -> &'static str {
        match self {
            NetworkType::Main => mainnet::HRP_UNIFIED_FVK,
            NetworkType::Test => testnet::HRP_UNIFIED_FVK,
            NetworkType::Regtest => regtest::HRP_UNIFIED_FVK,
        }
    }

    fn hrp_unified_ivk(&self) -> &'static str {
        match self {
            NetworkType::Main => mainnet::HRP_UNIFIED_IVK,
            NetworkType::Test => testnet::HRP_UNIFIED_IVK,
            NetworkType::Regtest => regtest::HRP_UNIFIED_IVK,
        }
    }
}

/// Zcash consensus parameters.
pub trait Parameters: Clone {
    /// Returns the type of network configured by this set of consensus parameters.
    fn network_type(&self) -> NetworkType;

    /// Returns the activation height for a particular network upgrade,
    /// if an activation height has been set.
    fn activation_height(&self, nu: NetworkUpgrade) -> Option<BlockHeight>;

    /// Determines whether the specified network upgrade is active as of the
    /// provided block height on the network to which this Parameters value applies.
    fn is_nu_active(&self, nu: NetworkUpgrade, height: BlockHeight) -> bool {
        self.activation_height(nu).is_some_and(|h| h <= height)
    }
}

impl<P: Parameters> Parameters for &P {
    fn network_type(&self) -> NetworkType {
        (*self).network_type()
    }

    fn activation_height(&self, nu: NetworkUpgrade) -> Option<BlockHeight> {
        (*self).activation_height(nu)
    }
}

impl<P: Parameters> private::Sealed for P {}

impl<P: Parameters> NetworkConstants for P {
    fn coin_type(&self) -> u32 {
        self.network_type().coin_type()
    }

    fn hrp_sapling_extended_spending_key(&self) -> &'static str {
        self.network_type().hrp_sapling_extended_spending_key()
    }

    fn hrp_sapling_extended_full_viewing_key(&self) -> &'static str {
        self.network_type().hrp_sapling_extended_full_viewing_key()
    }

    fn hrp_sapling_payment_address(&self) -> &'static str {
        self.network_type().hrp_sapling_payment_address()
    }

    fn b58_sprout_address_prefix(&self) -> [u8; 2] {
        self.network_type().b58_sprout_address_prefix()
    }

    fn b58_pubkey_address_prefix(&self) -> [u8; 2] {
        self.network_type().b58_pubkey_address_prefix()
    }

    fn b58_secret_key_prefix(&self) -> [u8; 1] {
        self.network_type().b58_secret_key_prefix()
    }

    fn b58_script_address_prefix(&self) -> [u8; 2] {
        self.network_type().b58_script_address_prefix()
    }

    fn hrp_tex_address(&self) -> &'static str {
        self.network_type().hrp_tex_address()
    }

    fn hrp_unified_address(&self) -> &'static str {
        self.network_type().hrp_unified_address()
    }

    fn hrp_unified_fvk(&self) -> &'static str {
        self.network_type().hrp_unified_fvk()
    }

    fn hrp_unified_ivk(&self) -> &'static str {
        self.network_type().hrp_unified_ivk()
    }
}

/// Marker struct for the production network.
#[derive(PartialEq, Eq, Copy, Clone, Debug)]
pub struct MainNetwork;

#[cfg(feature = "std")]
memuse::impl_no_dynamic_usage!(MainNetwork);

/// The production network.
pub const MAIN_NETWORK: MainNetwork = MainNetwork;

impl Parameters for MainNetwork {
    fn network_type(&self) -> NetworkType {
        NetworkType::Main
    }

    fn activation_height(&self, nu: NetworkUpgrade) -> Option<BlockHeight> {
        match nu {
            NetworkUpgrade::Overwinter => Some(BlockHeight(347_500)),
            NetworkUpgrade::Sapling => Some(BlockHeight(419_200)),
            // Ycash forked from Zcash at block 570_000; all later upgrades use
            // Ycash's own activation heights (see ycashd chainparams.cpp).
            NetworkUpgrade::Ycash => Some(BlockHeight(570_000)),
            NetworkUpgrade::Blossom => Some(BlockHeight(1_100_000)),
            NetworkUpgrade::Heartwood => Some(BlockHeight(1_100_003)),
            NetworkUpgrade::Canopy => Some(BlockHeight(1_100_006)),
            // Ycash has not activated NU5 or any later upgrade on mainnet.
            NetworkUpgrade::Nu5 => None,
            NetworkUpgrade::Nu6 => None,
            NetworkUpgrade::Nu6_1 => None,
            NetworkUpgrade::Nu6_2 => None,
            // PQREADY (post-quantum transparent signatures): not yet scheduled.
            NetworkUpgrade::PqReady => None,
            // The Ycash vault primitive: not yet scheduled.
            NetworkUpgrade::Vault => None,
            // Yugen (post-quantum shielded pool): regtest/devnet only.
            NetworkUpgrade::Yugen => None,
            #[cfg(zcash_unstable = "nu7")]
            NetworkUpgrade::Nu7 => None,
            #[cfg(zcash_unstable = "zfuture")]
            NetworkUpgrade::ZFuture => None,
        }
    }
}

/// Marker struct for the test network.
///
/// On Ycash this is the project's testnet, testnet-yb-fast: the re-forked testnet that ycashd's
/// `CTestNetParams` and `CTestNetFastParams` describe (`src/chainparams.cpp`), the default
/// `-testnet` profile of both node lines. The shadow-fork profiles testnet-yb-slow and
/// testnet-legacy copy mainnet's history instead and are not described by this type.
#[derive(PartialEq, Eq, Copy, Clone, Debug)]
pub struct TestNetwork;

#[cfg(feature = "std")]
memuse::impl_no_dynamic_usage!(TestNetwork);

/// The test network.
pub const TEST_NETWORK: TestNetwork = TestNetwork;

impl Parameters for TestNetwork {
    fn network_type(&self) -> NetworkType {
        NetworkType::Test
    }

    fn activation_height(&self, nu: NetworkUpgrade) -> Option<BlockHeight> {
        match nu {
            NetworkUpgrade::Overwinter => Some(BlockHeight(207_500)),
            NetworkUpgrade::Sapling => Some(BlockHeight(280_000)),
            // The re-forked Ycash testnet (ycashd chainparams.cpp, CTestNetParams): Zcash testnet
            // through 510,247, a new Ycash fork block at 510,248, then Blossom, Heartwood and
            // Canopy two blocks apart. The old Ycash testnet's 661,610 / 661,622 / 661,634 are
            // run by no node any more.
            NetworkUpgrade::Ycash => Some(BlockHeight(510_248)),
            NetworkUpgrade::Blossom => Some(BlockHeight(510_250)),
            NetworkUpgrade::Heartwood => Some(BlockHeight(510_252)),
            NetworkUpgrade::Canopy => Some(BlockHeight(510_254)),
            // Ycash has not activated NU5 or any later Zcash upgrade on testnet.
            NetworkUpgrade::Nu5 => None,
            NetworkUpgrade::Nu6 => None,
            NetworkUpgrade::Nu6_1 => None,
            NetworkUpgrade::Nu6_2 => None,
            // PQREADY on testnet-yb-fast: the recorded Vault height (the two share it there, so
            // the epoch at 510,400 is Vault's and no block is ever under PqReady's ID).
            NetworkUpgrade::PqReady => Some(BlockHeight(510_400)),
            // The Ycash vault primitive on testnet-yb-fast (ycashd chainparams.cpp,
            // CTestNetFastParams): H_V = 510,400, a placeholder until the testnet's launch
            // ceremony; this row follows ycashd's if it moves.
            NetworkUpgrade::Vault => Some(BlockHeight(510_400)),
            // Yugen (post-quantum shielded pool) on testnet-yb-fast (ycashd chainparams.cpp,
            // CTestNetFastParams, 6.23.0-beta5 on): 513,488; mainnet keeps none. This row follows
            // ycashd's if it moves.
            NetworkUpgrade::Yugen => Some(BlockHeight(513_488)),
            #[cfg(zcash_unstable = "nu7")]
            NetworkUpgrade::Nu7 => None,
            #[cfg(zcash_unstable = "zfuture")]
            NetworkUpgrade::ZFuture => None,
        }
    }
}

/// The enumeration of known Zcash networks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Network {
    /// Zcash Mainnet.
    MainNetwork,
    /// Zcash Testnet.
    TestNetwork,
}

#[cfg(feature = "std")]
memuse::impl_no_dynamic_usage!(Network);

impl Parameters for Network {
    fn network_type(&self) -> NetworkType {
        match self {
            Network::MainNetwork => NetworkType::Main,
            Network::TestNetwork => NetworkType::Test,
        }
    }

    fn activation_height(&self, nu: NetworkUpgrade) -> Option<BlockHeight> {
        match self {
            Network::MainNetwork => MAIN_NETWORK.activation_height(nu),
            Network::TestNetwork => TEST_NETWORK.activation_height(nu),
        }
    }
}

/// An event that occurs at a specified height on the Zcash chain, at which point the
/// consensus rules enforced by the network are altered.
///
/// See [ZIP 200](https://zips.z.cash/zip-0200) for more details.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetworkUpgrade {
    /// The [Overwinter] network upgrade.
    ///
    /// [Overwinter]: https://z.cash/upgrade/overwinter/
    Overwinter,
    /// The [Sapling] network upgrade.
    ///
    /// [Sapling]: https://z.cash/upgrade/sapling/
    Sapling,
    /// The [Ycash] network upgrade (fork from Zcash).
    ///
    /// [Ycash]: https://y.cash
    Ycash,
    /// The [Blossom] network upgrade.
    ///
    /// [Blossom]: https://z.cash/upgrade/blossom/
    Blossom,
    /// The [Heartwood] network upgrade.
    ///
    /// [Heartwood]: https://z.cash/upgrade/heartwood/
    Heartwood,
    /// The [Canopy] network upgrade.
    ///
    /// [Canopy]: https://z.cash/upgrade/canopy/
    Canopy,
    /// The [Nu5] network upgrade.
    ///
    /// [Nu5]: https://z.cash/upgrade/nu5/
    Nu5,
    /// The [Nu6] network upgrade.
    ///
    /// [Nu6]: https://z.cash/upgrade/nu6/
    Nu6,
    /// The [Nu6.1] network upgrade.
    ///
    /// [Nu6.1]: https://z.cash/upgrade/nu6.1/
    Nu6_1,
    /// The [Nu6.2] network upgrade.
    ///
    /// [Nu6.2]: https://z.cash/upgrade/nu6.2/
    Nu6_2,
    /// The Ycash PQREADY network upgrade (post-quantum transparent signatures and
    /// addresses), before Vault. A v4/Sapling-era upgrade like Vault.
    PqReady,
    /// The Ycash Vault network upgrade (the vault primitive: BIP68/BIP112
    /// relative timelocks and signer-set opcodes).
    Vault,
    /// The Ycash Yugen network upgrade (post-quantum shielded pool), after Vault.
    Yugen,
    /// The [Nu7 (proposed)] network upgrade.
    ///
    /// [Nu7 (proposed)]: https://z.cash/upgrade/nu7/
    #[cfg(zcash_unstable = "nu7")]
    Nu7,
    /// The ZFUTURE network upgrade.
    ///
    /// This upgrade is expected never to activate on mainnet;
    /// it is intended for use in integration testing of functionality
    /// that is a candidate for integration in a future network upgrade.
    #[cfg(zcash_unstable = "zfuture")]
    ZFuture,
}

#[cfg(feature = "std")]
memuse::impl_no_dynamic_usage!(NetworkUpgrade);

impl fmt::Display for NetworkUpgrade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NetworkUpgrade::Overwinter => write!(f, "Overwinter"),
            NetworkUpgrade::Sapling => write!(f, "Sapling"),
            NetworkUpgrade::Ycash => write!(f, "Ycash"),
            NetworkUpgrade::Blossom => write!(f, "Blossom"),
            NetworkUpgrade::Heartwood => write!(f, "Heartwood"),
            NetworkUpgrade::Canopy => write!(f, "Canopy"),
            NetworkUpgrade::Nu5 => write!(f, "Nu5"),
            NetworkUpgrade::Nu6 => write!(f, "Nu6"),
            NetworkUpgrade::Nu6_1 => write!(f, "Nu6.1"),
            NetworkUpgrade::Nu6_2 => write!(f, "Nu6.2"),
            NetworkUpgrade::PqReady => write!(f, "PQReady"),
            NetworkUpgrade::Vault => write!(f, "Vault"),
            NetworkUpgrade::Yugen => write!(f, "Yugen"),
            #[cfg(zcash_unstable = "nu7")]
            NetworkUpgrade::Nu7 => write!(f, "Nu7"),
            #[cfg(zcash_unstable = "zfuture")]
            NetworkUpgrade::ZFuture => write!(f, "ZFUTURE"),
        }
    }
}

impl NetworkUpgrade {
    fn branch_id(self) -> BranchId {
        match self {
            NetworkUpgrade::Overwinter => BranchId::Overwinter,
            NetworkUpgrade::Sapling => BranchId::Sapling,
            NetworkUpgrade::Ycash => BranchId::Ycash,
            NetworkUpgrade::Blossom => BranchId::Blossom,
            NetworkUpgrade::Heartwood => BranchId::Heartwood,
            NetworkUpgrade::Canopy => BranchId::Canopy,
            NetworkUpgrade::Nu5 => BranchId::Nu5,
            NetworkUpgrade::Nu6 => BranchId::Nu6,
            NetworkUpgrade::Nu6_1 => BranchId::Nu6_1,
            NetworkUpgrade::Nu6_2 => BranchId::Nu6_2,
            NetworkUpgrade::PqReady => BranchId::PqReady,
            NetworkUpgrade::Vault => BranchId::Vault,
            NetworkUpgrade::Yugen => BranchId::Yugen,
            #[cfg(zcash_unstable = "nu7")]
            NetworkUpgrade::Nu7 => BranchId::Nu7,
            #[cfg(zcash_unstable = "zfuture")]
            NetworkUpgrade::ZFuture => BranchId::ZFuture,
        }
    }
}

/// The network upgrades on the Zcash chain in order of activation.
///
/// This order corresponds to the activation heights, but because Rust enums are
/// full-fledged algebraic data types, we need to define it manually.
const UPGRADES_IN_ORDER: &[NetworkUpgrade] = &[
    NetworkUpgrade::Overwinter,
    NetworkUpgrade::Sapling,
    NetworkUpgrade::Ycash,
    NetworkUpgrade::Blossom,
    NetworkUpgrade::Heartwood,
    NetworkUpgrade::Canopy,
    NetworkUpgrade::Nu5,
    NetworkUpgrade::Nu6,
    NetworkUpgrade::Nu6_1,
    NetworkUpgrade::Nu6_2,
    NetworkUpgrade::PqReady,
    NetworkUpgrade::Vault,
    NetworkUpgrade::Yugen,
    #[cfg(zcash_unstable = "nu7")]
    NetworkUpgrade::Nu7,
];

/// The "grace period" defined in [ZIP 212].
///
/// [ZIP 212]: https://zips.z.cash/zip-0212#changes-to-the-process-of-receiving-sapling-or-orchard-notes
pub const ZIP212_GRACE_PERIOD: u32 = 3;

/// The number of blocks after which a coinbase output is considered mature and spendable.
///
/// From [§ 7.1.2 of the Zcash Protocol Specification][txnconsensus]:
/// > A transaction MUST NOT spend a transparent output of a coinbase transaction from a
/// > block less than 100 blocks prior to the spend.
///
/// [txnconsensus]: https://zips.z.cash/protocol/protocol.pdf#txnconsensus
pub const COINBASE_MATURITY_BLOCKS: u32 = 100;

/// A globally-unique identifier for a set of consensus rules within the Zcash chain.
///
/// Each branch ID in this enum corresponds to one of the epochs between a pair of Zcash
/// network upgrades. For example, `BranchId::Overwinter` corresponds to the blocks
/// starting at Overwinter activation, and ending the block before Sapling activation.
///
/// The main use of the branch ID is in signature generation: transactions commit to a
/// specific branch ID by including it as part of [`signature_hash`]. This ensures
/// two-way replay protection for transactions across network upgrades.
///
/// See [ZIP 200](https://zips.z.cash/zip-0200) for more details.
///
/// [`signature_hash`]: https://docs.rs/zcash_primitives/latest/zcash_primitives/transaction/sighash/fn.signature_hash.html
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BranchId {
    /// The consensus rules at the launch of Zcash.
    Sprout,
    /// The consensus rules deployed by [`NetworkUpgrade::Overwinter`].
    Overwinter,
    /// The consensus rules deployed by [`NetworkUpgrade::Sapling`].
    Sapling,
    /// The consensus rules deployed by [`NetworkUpgrade::Ycash`].
    Ycash,
    /// The consensus rules deployed by [`NetworkUpgrade::Blossom`].
    Blossom,
    /// The consensus rules deployed by [`NetworkUpgrade::Heartwood`].
    Heartwood,
    /// The consensus rules deployed by [`NetworkUpgrade::Canopy`].
    Canopy,
    /// The consensus rules deployed by [`NetworkUpgrade::Nu5`].
    Nu5,
    /// The consensus rules deployed by [`NetworkUpgrade::Nu6`].
    Nu6,
    /// The consensus rules deployed by [`NetworkUpgrade::Nu6_1`].
    Nu6_1,
    /// The consensus rules deployed by [`NetworkUpgrade::Nu6_2`].
    Nu6_2,
    /// The consensus rules deployed by [`NetworkUpgrade::PqReady`].
    PqReady,
    /// The consensus rules deployed by [`NetworkUpgrade::Vault`].
    Vault,
    /// The consensus rules deployed by [`NetworkUpgrade::Yugen`].
    Yugen,
    /// testnet-yb-slow's shadow-fork upgrade: Canopy's rules under the network's own branch ID.
    ///
    /// The Ycash testnets testnet-yb-slow and testnet-legacy copy Ycash mainnet's history up to
    /// a split height and continue from there under branch IDs mainnet never uses, so a
    /// signature made on them is invalid on mainnet and the reverse. Only the ID differs; see
    /// [`BranchId::rules`]. There is no [`NetworkUpgrade`] for it: ycashd computes the epoch.
    SlowShadow,
    /// testnet-legacy's shadow-fork upgrade: Canopy's rules under the network's own branch ID.
    LegacyShadow,
    /// testnet-yb-slow's Vault upgrade: [`BranchId::Vault`]'s rules under the network's own
    /// branch ID, never mainnet's `0x6d5b7a31`.
    SlowVault,
    /// testnet-yb-slow's PQREADY upgrade: [`BranchId::PqReady`]'s rules under the network's own
    /// branch ID, never mainnet's `0x50515231`.
    SlowPqReady,
    /// The consensus rules to be deployed by [`NetworkUpgrade::Nu7`].
    #[cfg(zcash_unstable = "nu7")]
    Nu7,
    /// Candidates for future consensus rules; this branch will never
    /// activate on mainnet.
    #[cfg(zcash_unstable = "zfuture")]
    ZFuture,
}

#[cfg(feature = "std")]
memuse::impl_no_dynamic_usage!(BranchId);

impl TryFrom<u32> for BranchId {
    type Error = &'static str;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(BranchId::Sprout),
            0x5ba8_1b19 => Ok(BranchId::Overwinter),
            0x76b8_09bb => Ok(BranchId::Sapling),
            // Ycash uses its own consensus branch IDs from the Ycash upgrade
            // onward (see ycashd consensus/upgrades.cpp).
            0x374d_694f => Ok(BranchId::Ycash),
            0x8e47_1bd6 => Ok(BranchId::Blossom),
            0x6631_4da3 => Ok(BranchId::Heartwood),
            0x19bd_2d2f => Ok(BranchId::Canopy),
            0xf919_a198 => Ok(BranchId::Nu5),
            0xc8e7_1055 => Ok(BranchId::Nu6),
            0x4dec_4df0 => Ok(BranchId::Nu6_1),
            0x5437_f330 => Ok(BranchId::Nu6_2),
            0x5051_5231 => Ok(BranchId::PqReady),
            0x6d5b_7a31 => Ok(BranchId::Vault),
            0x5947_4e30 => Ok(BranchId::Yugen),
            // The Ycash shadow-fork testnets' own IDs (ycashd chainparams.cpp, testnet-yb-slow
            // and testnet-legacy); they collide with no Zcash or Ycash branch ID.
            0x57a2_4d5d => Ok(BranchId::SlowShadow),
            0x3570_6728 => Ok(BranchId::LegacyShadow),
            0xe1f1_cc08 => Ok(BranchId::SlowVault),
            0xca64_035f => Ok(BranchId::SlowPqReady),
            #[cfg(zcash_unstable = "nu7")]
            0xffff_ffff => Ok(BranchId::Nu7),
            #[cfg(zcash_unstable = "zfuture")]
            0xffff_ffff => Ok(BranchId::ZFuture),
            _ => Err("Unknown consensus branch ID"),
        }
    }
}

impl From<BranchId> for u32 {
    fn from(consensus_branch_id: BranchId) -> u32 {
        match consensus_branch_id {
            BranchId::Sprout => 0,
            BranchId::Overwinter => 0x5ba8_1b19,
            BranchId::Sapling => 0x76b8_09bb,
            BranchId::Ycash => 0x374d_694f,
            BranchId::Blossom => 0x8e47_1bd6,
            BranchId::Heartwood => 0x6631_4da3,
            BranchId::Canopy => 0x19bd_2d2f,
            BranchId::Nu5 => 0xf919_a198,
            BranchId::Nu6 => 0xc8e7_1055,
            BranchId::Nu6_1 => 0x4dec_4df0,
            BranchId::Nu6_2 => 0x5437_f330,
            BranchId::PqReady => 0x5051_5231,
            BranchId::Vault => 0x6d5b_7a31,
            BranchId::Yugen => 0x5947_4e30,
            BranchId::SlowShadow => 0x57a2_4d5d,
            BranchId::LegacyShadow => 0x3570_6728,
            BranchId::SlowVault => 0xe1f1_cc08,
            BranchId::SlowPqReady => 0xca64_035f,
            #[cfg(zcash_unstable = "nu7")]
            BranchId::Nu7 => 0xffff_ffff,
            #[cfg(zcash_unstable = "zfuture")]
            BranchId::ZFuture => 0xffff_ffff,
        }
    }
}

impl BranchId {
    /// Returns the branch whose consensus rules this branch ID stands for.
    ///
    /// This is `self` for every branch except the Ycash shadow-fork testnets' own IDs, which
    /// carry the rules of another branch under a different ID: [`BranchId::SlowShadow`] and
    /// [`BranchId::LegacyShadow`] stand for [`BranchId::Canopy`] (the epoch before the split on
    /// Ycash mainnet), [`BranchId::SlowVault`] for [`BranchId::Vault`] and
    /// [`BranchId::SlowPqReady`] for [`BranchId::PqReady`]. Signatures commit to the
    /// ID itself (`u32::from(self)`), never to `rules()`.
    pub fn rules(&self) -> BranchId {
        match self {
            BranchId::SlowShadow | BranchId::LegacyShadow => BranchId::Canopy,
            BranchId::SlowVault => BranchId::Vault,
            BranchId::SlowPqReady => BranchId::PqReady,
            other => *other,
        }
    }

    /// Returns the branch ID corresponding to the consensus rule set that is active at
    /// the given height.
    ///
    /// This is the branch ID that should be used when creating transactions.
    pub fn for_height<P: Parameters>(parameters: &P, height: BlockHeight) -> Self {
        for nu in UPGRADES_IN_ORDER.iter().rev() {
            if parameters.is_nu_active(*nu, height) {
                return nu.branch_id();
            }
        }

        // Sprout rules apply before any network upgrade
        BranchId::Sprout
    }

    /// Returns the range of heights for the consensus epoch associated with this branch id.
    ///
    /// The resulting tuple implements the [`RangeBounds<BlockHeight>`] trait.
    pub fn height_range<P: Parameters>(&self, params: &P) -> Option<impl RangeBounds<BlockHeight>> {
        self.height_bounds(params).map(|(lower, upper)| {
            (
                Bound::Included(lower),
                upper.map_or(Bound::Unbounded, Bound::Excluded),
            )
        })
    }

    /// Returns the range of heights for the consensus epoch associated with this branch id.
    ///
    /// The return type of this value is slightly more precise than [`Self::height_range`]:
    /// - `Some((x, Some(y)))` means that the consensus rules corresponding to this branch id
    ///   are in effect for the range `x..y`
    /// - `Some((x, None))` means that the consensus rules corresponding to this branch id are
    ///   in effect for the range `x..`
    /// - `None` means that the consensus rules corresponding to this branch id are never in effect.
    pub fn height_bounds<P: Parameters>(
        &self,
        params: &P,
    ) -> Option<(BlockHeight, Option<BlockHeight>)> {
        match self {
            BranchId::Sprout => params
                .activation_height(NetworkUpgrade::Overwinter)
                .map(|upper| (BlockHeight(0), Some(upper))),
            BranchId::Overwinter => params
                .activation_height(NetworkUpgrade::Overwinter)
                .map(|lower| (lower, params.activation_height(NetworkUpgrade::Sapling))),
            BranchId::Sapling => params
                .activation_height(NetworkUpgrade::Sapling)
                .map(|lower| (lower, params.activation_height(NetworkUpgrade::Ycash))),
            BranchId::Ycash => params
                .activation_height(NetworkUpgrade::Ycash)
                .map(|lower| (lower, params.activation_height(NetworkUpgrade::Blossom))),
            BranchId::Blossom => params
                .activation_height(NetworkUpgrade::Blossom)
                .map(|lower| (lower, params.activation_height(NetworkUpgrade::Heartwood))),
            BranchId::Heartwood => params
                .activation_height(NetworkUpgrade::Heartwood)
                .map(|lower| (lower, params.activation_height(NetworkUpgrade::Canopy))),
            BranchId::Canopy => params
                .activation_height(NetworkUpgrade::Canopy)
                .map(|lower| (lower, params.activation_height(NetworkUpgrade::Nu5))),
            BranchId::Nu5 => params
                .activation_height(NetworkUpgrade::Nu5)
                .map(|lower| (lower, params.activation_height(NetworkUpgrade::Nu6))),
            BranchId::Nu6 => params
                .activation_height(NetworkUpgrade::Nu6)
                .map(|lower| (lower, params.activation_height(NetworkUpgrade::Nu6_1))),
            BranchId::Nu6_1 => params
                .activation_height(NetworkUpgrade::Nu6_1)
                .map(|lower| (lower, params.activation_height(NetworkUpgrade::Nu6_2))),
            BranchId::Nu6_2 => params
                .activation_height(NetworkUpgrade::Nu6_2)
                .map(|lower| (lower, params.activation_height(NetworkUpgrade::PqReady))),
            BranchId::PqReady => params
                .activation_height(NetworkUpgrade::PqReady)
                .map(|lower| (lower, params.activation_height(NetworkUpgrade::Vault))),
            BranchId::Vault => params
                .activation_height(NetworkUpgrade::Vault)
                .map(|lower| (lower, params.activation_height(NetworkUpgrade::Yugen))),
            BranchId::Yugen => params
                .activation_height(NetworkUpgrade::Yugen)
                .map(|lower| {
                    #[cfg(zcash_unstable = "nu7")]
                    let upper = params.activation_height(NetworkUpgrade::Nu7);
                    #[cfg(zcash_unstable = "zfuture")]
                    let upper = params.activation_height(NetworkUpgrade::ZFuture);
                    #[cfg(not(any(zcash_unstable = "nu7", zcash_unstable = "zfuture")))]
                    let upper = None;
                    (lower, upper)
                }),
            // A shadow-fork testnet's epochs are computed by ycashd from its own chain
            // parameters; no `Parameters` here knows them.
            BranchId::SlowShadow
            | BranchId::LegacyShadow
            | BranchId::SlowVault
            | BranchId::SlowPqReady => None,
            #[cfg(zcash_unstable = "nu7")]
            BranchId::Nu7 => params
                .activation_height(NetworkUpgrade::Nu7)
                .map(|lower| (lower, None)),
            #[cfg(zcash_unstable = "zfuture")]
            BranchId::ZFuture => params
                .activation_height(NetworkUpgrade::ZFuture)
                .map(|lower| (lower, None)),
        }
    }

    pub fn sprout_uses_groth_proofs(&self) -> bool {
        !matches!(self, BranchId::Sprout | BranchId::Overwinter)
    }

    // Returns `true` for consensus branches that support the Sprout protocol, `false` otherwise..
    pub fn has_sprout(&self) -> bool {
        use BranchId::*;
        match self {
            Sprout | Overwinter | Sapling | Ycash | Blossom | Heartwood | Canopy | Nu5 | Nu6
            | Nu6_1 | Nu6_2 | PqReady | Vault | Yugen | SlowShadow | LegacyShadow | SlowVault
            | SlowPqReady => true,
            #[cfg(zcash_unstable = "nu7")]
            BranchId::Nu7 => false,
            #[cfg(zcash_unstable = "zfuture")]
            BranchId::ZFuture => false,
        }
    }

    // Returns `true` for consensus branches that support the Sapling protocol, `false` otherwise..
    pub fn has_sapling(&self) -> bool {
        use BranchId::*;
        match self {
            Sprout | Overwinter => false,
            Sapling | Ycash | Blossom | Heartwood | Canopy | Nu5 | Nu6 | Nu6_1 | Nu6_2
            | PqReady | Vault | Yugen | SlowShadow | LegacyShadow | SlowVault | SlowPqReady => true,
            #[cfg(zcash_unstable = "nu7")]
            BranchId::Nu7 => true,
            #[cfg(zcash_unstable = "zfuture")]
            BranchId::ZFuture => true,
        }
    }

    // Returns `true` for consensus branches that support the Orchard protocol, `false` otherwise.
    pub fn has_orchard(&self) -> bool {
        use BranchId::*;
        match self {
            // Vault is a v4/Sapling-era upgrade on Ycash: no Orchard, no v5
            // (ycashd ContextualCheckTransaction rejects a non-Sapling version
            // group under Vault, quantum spec rule R-A3). PQREADY, which carries the
            // post-quantum signatures Vault used to carry, starts the same rule.
            Sprout | Overwinter | Sapling | Ycash | Blossom | Heartwood | Canopy | PqReady
            | Vault | Yugen | SlowShadow | LegacyShadow | SlowVault | SlowPqReady => false,
            Nu5 | Nu6 | Nu6_1 | Nu6_2 => true,
            #[cfg(zcash_unstable = "nu7")]
            BranchId::Nu7 => true,
            #[cfg(zcash_unstable = "zfuture")]
            BranchId::ZFuture => true,
        }
    }
}

#[cfg(any(test, feature = "test-dependencies"))]
pub mod testing {
    use proptest::sample::select;
    use proptest::strategy::{Just, Strategy};

    use super::{BlockHeight, BranchId, Parameters};

    pub fn arb_branch_id() -> impl Strategy<Value = BranchId> {
        select(vec![
            BranchId::Sprout,
            BranchId::Overwinter,
            BranchId::Sapling,
            BranchId::Ycash,
            BranchId::Blossom,
            BranchId::Heartwood,
            BranchId::Canopy,
            BranchId::Nu5,
            BranchId::Nu6,
            BranchId::Nu6_1,
            BranchId::Nu6_2,
            BranchId::PqReady,
            BranchId::Vault,
            BranchId::SlowShadow,
            BranchId::LegacyShadow,
            BranchId::SlowVault,
            BranchId::SlowPqReady,
            #[cfg(zcash_unstable = "nu7")]
            BranchId::Nu7,
            #[cfg(zcash_unstable = "zfuture")]
            BranchId::ZFuture,
        ])
    }

    pub fn arb_height<P: Parameters>(
        branch_id: BranchId,
        params: &P,
    ) -> impl Strategy<Value = Option<BlockHeight>> {
        branch_id
            .height_bounds(params)
            .map_or(Strategy::boxed(Just(None)), |(lower, upper)| {
                Strategy::boxed(
                    (lower.0..upper.map_or(u32::MAX, |u| u.0)).prop_map(|h| Some(BlockHeight(h))),
                )
            })
    }

    #[cfg(feature = "test-dependencies")]
    impl incrementalmerkletree_testing::TestCheckpoint for BlockHeight {
        fn from_u64(value: u64) -> Self {
            BlockHeight(u32::try_from(value).expect("Test checkpoint ids do not exceed 32 bits"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BlockHeight, BranchId, MAIN_NETWORK, NetworkUpgrade, Parameters, UPGRADES_IN_ORDER,
    };

    #[test]
    fn nu_ordering() {
        for i in 1..UPGRADES_IN_ORDER.len() {
            let nu_a = UPGRADES_IN_ORDER[i - 1];
            let nu_b = UPGRADES_IN_ORDER[i];
            match (
                MAIN_NETWORK.activation_height(nu_a),
                MAIN_NETWORK.activation_height(nu_b),
            ) {
                (Some(a), Some(b)) if a < b => (),
                (Some(_), None) => (),
                (None, None) => (),
                _ => panic!(
                    "{} should not be before {} in UPGRADES_IN_ORDER",
                    nu_a, nu_b
                ),
            }
        }
    }

    #[test]
    fn nu_is_active() {
        assert!(!MAIN_NETWORK.is_nu_active(NetworkUpgrade::Overwinter, BlockHeight(0)));
        assert!(!MAIN_NETWORK.is_nu_active(NetworkUpgrade::Overwinter, BlockHeight(347_499)));
        assert!(MAIN_NETWORK.is_nu_active(NetworkUpgrade::Overwinter, BlockHeight(347_500)));
    }

    #[test]
    fn branch_id_from_u32() {
        assert_eq!(BranchId::try_from(0), Ok(BranchId::Sprout));
        assert!(BranchId::try_from(1).is_err());
        assert_eq!(BranchId::try_from(0x5051_5231), Ok(BranchId::PqReady));
        assert_eq!(u32::from(BranchId::PqReady), 0x5051_5231);
        assert_eq!(BranchId::try_from(0x6d5b_7a31), Ok(BranchId::Vault));
        assert_eq!(u32::from(BranchId::Vault), 0x6d5b_7a31);
        assert_eq!(BranchId::try_from(0x5947_4e30), Ok(BranchId::Yugen));
        assert_eq!(u32::from(BranchId::Yugen), 0x5947_4e30);
        assert!(!BranchId::Yugen.has_orchard());
    }

    #[test]
    fn shadow_fork_branch_ids() {
        // The Ycash shadow-fork testnets' IDs round-trip, are distinct from each other and from
        // every other branch ID, and carry the rules of the branch they stand for.
        let shadow = [
            (BranchId::SlowShadow, 0x57a2_4d5d, BranchId::Canopy),
            (BranchId::LegacyShadow, 0x3570_6728, BranchId::Canopy),
            (BranchId::SlowVault, 0xe1f1_cc08, BranchId::Vault),
            (BranchId::SlowPqReady, 0xca64_035f, BranchId::PqReady),
        ];
        let others = [
            BranchId::Sprout,
            BranchId::Overwinter,
            BranchId::Sapling,
            BranchId::Ycash,
            BranchId::Blossom,
            BranchId::Heartwood,
            BranchId::Canopy,
            BranchId::Nu5,
            BranchId::Nu6,
            BranchId::Nu6_1,
            BranchId::Nu6_2,
            BranchId::PqReady,
            BranchId::Vault,
            BranchId::Yugen,
        ];
        for (b, id, rules) in shadow {
            assert_eq!(BranchId::try_from(id), Ok(b));
            assert_eq!(u32::from(b), id);
            assert_eq!(b.rules(), rules);
            assert_ne!(b, rules);
            assert_eq!(b.has_sprout(), rules.has_sprout());
            assert_eq!(b.has_sapling(), rules.has_sapling());
            assert_eq!(b.has_orchard(), rules.has_orchard());
            assert_eq!(
                b.sprout_uses_groth_proofs(),
                rules.sprout_uses_groth_proofs()
            );
            assert!(b.height_bounds(&MAIN_NETWORK).is_none());
            for o in others {
                assert_ne!(u32::from(o), id);
                assert_eq!(o.rules(), o);
            }
            // Zcash's own IDs for the upgrades Ycash renumbered, the proposed NU7, and ZFUTURE.
            for z in [
                0x2bb4_0e60u32,
                0xf5b9_230b,
                0xe9ff_75a6,
                0xc2d6_d0b4,
                0x7719_0ad8,
                0xffff_ffff,
                0x7473_6554,
            ] {
                assert_ne!(z, id);
            }
        }
        assert_ne!(u32::from(BranchId::SlowVault), u32::from(BranchId::Vault));
        assert_ne!(
            u32::from(BranchId::SlowPqReady),
            u32::from(BranchId::SlowVault)
        );
        assert_ne!(
            u32::from(BranchId::SlowPqReady),
            u32::from(BranchId::SlowShadow)
        );
        assert_ne!(
            u32::from(BranchId::SlowPqReady),
            u32::from(BranchId::LegacyShadow)
        );
        assert_ne!(
            u32::from(BranchId::SlowShadow),
            u32::from(BranchId::LegacyShadow)
        );
        // Mainnet never reaches them: its branch at every height stays its own.
        for h in [0u32, 570_000, 1_100_006, 5_000_000] {
            let b = BranchId::for_height(&MAIN_NETWORK, BlockHeight(h));
            assert_eq!(b.rules(), b);
        }
    }

    #[test]
    fn vault_is_sapling_era_without_orchard() {
        // Quantum spec R-A3: Vault is a v4/Sapling-era upgrade on Ycash (no Orchard, no v5).
        assert!(!BranchId::Vault.has_orchard());
        assert!(BranchId::Vault.has_sapling());
        assert!(BranchId::Vault.sprout_uses_groth_proofs());
    }

    #[test]
    fn pqready_is_sapling_era_without_orchard() {
        // PQREADY starts R-A3: a v4/Sapling-era upgrade, placed directly before Vault.
        assert!(!BranchId::PqReady.has_orchard());
        assert!(BranchId::PqReady.has_sapling());
        assert!(BranchId::PqReady.has_sprout());
        assert!(BranchId::PqReady.sprout_uses_groth_proofs());
        let pos = |nu| UPGRADES_IN_ORDER.iter().position(|u| *u == nu).unwrap();
        assert_eq!(pos(NetworkUpgrade::PqReady) + 1, pos(NetworkUpgrade::Vault));
        assert_eq!(pos(NetworkUpgrade::Vault) + 1, pos(NetworkUpgrade::Yugen));
        assert_eq!(NetworkUpgrade::PqReady.branch_id(), BranchId::PqReady);
    }

    #[test]
    fn branch_id_for_height() {
        assert_eq!(
            BranchId::for_height(&MAIN_NETWORK, BlockHeight(0)),
            BranchId::Sprout,
        );
        assert_eq!(
            BranchId::for_height(&MAIN_NETWORK, BlockHeight(419_199)),
            BranchId::Overwinter,
        );
        assert_eq!(
            BranchId::for_height(&MAIN_NETWORK, BlockHeight(419_200)),
            BranchId::Sapling,
        );
        assert_eq!(
            BranchId::for_height(&MAIN_NETWORK, BlockHeight(569_999)),
            BranchId::Sapling,
        );
        assert_eq!(
            BranchId::for_height(&MAIN_NETWORK, BlockHeight(570_000)),
            BranchId::Ycash,
        );
        assert_eq!(
            BranchId::for_height(&MAIN_NETWORK, BlockHeight(1_099_999)),
            BranchId::Ycash,
        );
        assert_eq!(
            BranchId::for_height(&MAIN_NETWORK, BlockHeight(1_100_000)),
            BranchId::Blossom,
        );
        assert_eq!(
            BranchId::for_height(&MAIN_NETWORK, BlockHeight(1_100_003)),
            BranchId::Heartwood,
        );
        assert_eq!(
            BranchId::for_height(&MAIN_NETWORK, BlockHeight(1_100_006)),
            BranchId::Canopy,
        );
        // Ycash has not activated NU5 or later upgrades, so Canopy rules
        // remain in effect indefinitely.
        assert_eq!(
            BranchId::for_height(&MAIN_NETWORK, BlockHeight(5_000_000)),
            BranchId::Canopy,
        );
    }

    // Kills: TestNetwork::activation_height -> None.
    #[test]
    fn testnet_activation_heights() {
        use super::TEST_NETWORK;
        assert_eq!(
            TEST_NETWORK.activation_height(NetworkUpgrade::Sapling),
            Some(BlockHeight(280_000))
        );
        assert_eq!(
            TEST_NETWORK.activation_height(NetworkUpgrade::Ycash),
            Some(BlockHeight(510_248))
        );
        assert_eq!(
            TEST_NETWORK.activation_height(NetworkUpgrade::Vault),
            Some(BlockHeight(510_400))
        );
        assert_eq!(MAIN_NETWORK.activation_height(NetworkUpgrade::Vault), None);
        assert_eq!(
            TEST_NETWORK.activation_height(NetworkUpgrade::PqReady),
            Some(BlockHeight(510_400))
        );
        assert_eq!(
            MAIN_NETWORK.activation_height(NetworkUpgrade::PqReady),
            None
        );
        assert_eq!(
            TEST_NETWORK.activation_height(NetworkUpgrade::Yugen),
            Some(BlockHeight(513_488))
        );
        assert_eq!(MAIN_NETWORK.activation_height(NetworkUpgrade::Yugen), None);
    }

    // Kills: <NetworkUpgrade as Display>::fmt -> Ok(Default::default()).
    #[test]
    fn network_upgrade_display() {
        use alloc::string::ToString;
        assert_eq!(NetworkUpgrade::PqReady.to_string(), "PQReady");
        assert_eq!(NetworkUpgrade::Vault.to_string(), "Vault");
        assert_eq!(NetworkUpgrade::Ycash.to_string(), "Ycash");
        assert_eq!(NetworkUpgrade::Nu6_1.to_string(), "Nu6.1");
    }

    // Kills: BranchId::height_bounds -> None.
    #[test]
    fn branch_height_bounds() {
        use super::TEST_NETWORK;
        assert_eq!(
            BranchId::Sapling.height_bounds(&TEST_NETWORK),
            Some((BlockHeight(280_000), Some(BlockHeight(510_248))))
        );
        assert_eq!(
            BranchId::Sprout.height_bounds(&TEST_NETWORK),
            Some((BlockHeight(0), Some(BlockHeight(207_500))))
        );
        assert_eq!(
            BranchId::Vault.height_bounds(&TEST_NETWORK),
            Some((BlockHeight(510_400), Some(BlockHeight(513_488))))
        );
        assert_eq!(BranchId::Vault.height_bounds(&MAIN_NETWORK), None);
        // PQREADY shares Vault's height on testnet-yb-fast: its epoch is empty there.
        assert_eq!(
            BranchId::PqReady.height_bounds(&TEST_NETWORK),
            Some((BlockHeight(510_400), Some(BlockHeight(510_400))))
        );
        assert_eq!(BranchId::PqReady.height_bounds(&MAIN_NETWORK), None);
        assert_eq!(
            BranchId::Yugen.height_bounds(&TEST_NETWORK),
            Some((BlockHeight(513_488), None))
        );
        assert_eq!(BranchId::Yugen.height_bounds(&MAIN_NETWORK), None);
    }

    /// ycashd's upgrade schedules (ycash6 `upgrade/vault` @ 01d983770a, `src/chainparams.cpp`
    /// `CMainParams` 122-157, `CTestNetParams` 441-473, `CTestNetFastParams` 652; branch IDs
    /// `src/consensus/upgrades.cpp` 14-98): (upgrade, activation height, consensus branch ID).
    /// Nothing else is scheduled on either network (NU5..NU6.2 `NO_ACTIVATION_HEIGHT`, mainnet's
    /// Vault unset until its release).
    const YCASHD_MAINNET: [(NetworkUpgrade, u32, u32); 6] = [
        (NetworkUpgrade::Overwinter, 347_500, 0x5ba8_1b19),
        (NetworkUpgrade::Sapling, 419_200, 0x76b8_09bb),
        (NetworkUpgrade::Ycash, 570_000, 0x374d_694f),
        (NetworkUpgrade::Blossom, 1_100_000, 0x8e47_1bd6),
        (NetworkUpgrade::Heartwood, 1_100_003, 0x6631_4da3),
        (NetworkUpgrade::Canopy, 1_100_006, 0x19bd_2d2f),
    ];
    const YCASHD_TESTNET_FAST: [(NetworkUpgrade, u32, u32); 9] = [
        (NetworkUpgrade::Overwinter, 207_500, 0x5ba8_1b19),
        (NetworkUpgrade::Sapling, 280_000, 0x76b8_09bb),
        (NetworkUpgrade::Ycash, 510_248, 0x374d_694f),
        (NetworkUpgrade::Blossom, 510_250, 0x8e47_1bd6),
        (NetworkUpgrade::Heartwood, 510_252, 0x6631_4da3),
        (NetworkUpgrade::Canopy, 510_254, 0x19bd_2d2f),
        // PQREADY shares Vault's height: the later entry names the epoch, as in ycashd's
        // CurrentEpoch (the highest active index).
        (NetworkUpgrade::PqReady, 510_400, 0x5051_5231),
        (NetworkUpgrade::Vault, 510_400, 0x6d5b_7a31),
        // Yugen (ycash6 upgrade/pqready CTestNetFastParams; branch ID "YGN0").
        (NetworkUpgrade::Yugen, 513_488, 0x5947_4e30),
    ];

    /// The consensus branch ID ycashd uses at `height`, from a schedule above.
    fn ycashd_branch_at(schedule: &[(NetworkUpgrade, u32, u32)], height: u32) -> u32 {
        schedule
            .iter()
            .rev()
            .find(|(_, h, _)| *h <= height)
            .map_or(0, |(_, _, id)| *id)
    }

    fn assert_schedule<P: Parameters>(params: &P, schedule: &[(NetworkUpgrade, u32, u32)]) {
        for nu in UPGRADES_IN_ORDER {
            let want = schedule
                .iter()
                .find(|(n, _, _)| n == nu)
                .map(|(_, h, _)| BlockHeight(*h));
            assert_eq!(params.activation_height(*nu), want, "{nu}");
        }
        for (nu, h, id) in schedule {
            assert_eq!(u32::from(nu.branch_id()), *id, "{nu}");
            // Each side of every boundary.
            for height in [h - 1, *h, h + 1] {
                assert_eq!(
                    u32::from(BranchId::for_height(params, BlockHeight(height))),
                    ycashd_branch_at(schedule, height),
                    "{nu} at {height}"
                );
            }
        }
    }

    // Mainnet is unchanged by the testnet schedule: every upgrade and both sides of every
    // boundary carry ycashd's branch ID, and Canopy stays in effect after 1,100,006.
    #[test]
    fn mainnet_schedule_matches_ycashd() {
        assert_schedule(&MAIN_NETWORK, &YCASHD_MAINNET);
        for h in [0, 1, 347_499, 2_000_000, 5_000_000] {
            assert_eq!(
                u32::from(BranchId::for_height(&MAIN_NETWORK, BlockHeight(h))),
                ycashd_branch_at(&YCASHD_MAINNET, h),
                "{h}"
            );
        }
    }

    // TEST_NETWORK is testnet-yb-fast: ycashd's heights, Vault at 510,400, and the branch a
    // transaction for any of these heights signs under.
    #[test]
    fn testnet_fast_schedule_matches_ycashd() {
        use super::TEST_NETWORK;
        assert_schedule(&TEST_NETWORK, &YCASHD_TESTNET_FAST);
        let at = |h| BranchId::for_height(&TEST_NETWORK, BlockHeight(h));
        assert_eq!(at(510_247), BranchId::Sapling);
        assert_eq!(at(510_248), BranchId::Ycash);
        assert_eq!(at(510_250), BranchId::Blossom);
        assert_eq!(at(510_252), BranchId::Heartwood);
        assert_eq!(at(510_254), BranchId::Canopy);
        assert_eq!(at(510_399), BranchId::Canopy);
        assert_eq!(at(510_400), BranchId::Vault);
        assert_eq!(at(510_421), BranchId::Vault);
        assert_eq!(u32::from(at(510_421)), 0x6d5b_7a31);
        assert_eq!(u32::from(at(510_300)), 0x19bd_2d2f);
        assert_eq!(at(513_487), BranchId::Vault);
        assert_eq!(at(513_488), BranchId::Yugen);
        assert_eq!(u32::from(at(513_489)), 0x5947_4e30);
        assert!(!at(513_488).has_orchard());
        // Vault on Ycash is v4/Sapling-era: no Orchard at any testnet height.
        assert!(!at(510_421).has_orchard());
        // The upgrades are in UPGRADES_IN_ORDER's order on testnet as well.
        let mut last = BlockHeight(0);
        for nu in UPGRADES_IN_ORDER {
            if let Some(h) = TEST_NETWORK.activation_height(*nu) {
                // PQREADY and Vault share a height; no other pair does.
                assert!(
                    h > last || (*nu == NetworkUpgrade::Vault && h == last),
                    "{nu}"
                );
                last = h;
            }
        }
    }

    // Kills: BranchId::has_sprout -> true and -> false.
    #[test]
    fn branch_has_sprout() {
        assert!(BranchId::Vault.has_sprout());
        assert!(BranchId::Sprout.has_sprout());
        #[cfg(zcash_unstable = "nu7")]
        assert!(!BranchId::Nu7.has_sprout());
    }

    // Kills: BranchId::has_sapling -> true.
    #[test]
    fn branch_has_sapling() {
        assert!(!BranchId::Sprout.has_sapling());
        assert!(!BranchId::Overwinter.has_sapling());
        assert!(BranchId::Vault.has_sapling());
    }

    // Kills: BranchId::has_orchard -> false.
    #[test]
    fn branch_has_orchard() {
        assert!(BranchId::Nu5.has_orchard());
        assert!(BranchId::Nu6_2.has_orchard());
        assert!(!BranchId::Vault.has_orchard());
    }
}
