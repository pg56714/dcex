mod account;
mod broker;
mod client;

mod endpoints;
mod market;
mod p2p;
mod params;
mod private;
mod signing;
mod trade;
mod websocket;
mod wrappers;

pub use client::{MexcApi, MexcClient};
pub use websocket::{MexcFuturesWebSocket, MexcPrivateWebSocket, MexcPublicWebSocket};

#[cfg(test)]
mod tests;

mod stream;

mod convert;

mod subaccount;

mod stp;

mod schema_requests;

mod batch;

mod withdrawals;

mod transfers;
