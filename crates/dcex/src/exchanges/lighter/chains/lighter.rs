use super::LighterEndpointProfile;

pub const MAINNET: LighterEndpointProfile = LighterEndpointProfile {
    name: "mainnet",
    api_url: "https://mainnet.zklighter.elliot.ai",
    ws_url: "wss://mainnet.zklighter.elliot.ai/stream",
    explorer_url: "https://explorer.elliot.ai/api",
    chain_id: 304,
};

/// The API reference moved testnet to `api.testnet.lighter.xyz`; the old
/// `testnet.zklighter.elliot.ai` host answers 502.
pub const TESTNET: LighterEndpointProfile = LighterEndpointProfile {
    name: "testnet",
    api_url: "https://api.testnet.lighter.xyz",
    ws_url: "wss://api.testnet.lighter.xyz/stream",
    explorer_url: "https://explorerapi.testnet.lighter.xyz/api",
    chain_id: 300,
};
