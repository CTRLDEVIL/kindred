use std::sync::Arc;

#[cfg(feature = "iroh")]
use kindred_wire::GameMessage;

#[cfg(feature = "iroh")]
use crate::IrohConfig;
#[cfg(feature = "iroh")]
use crate::IrohTransport;
use crate::{LoopbackNetwork, NetError, Transport};

pub type TransportFactory = Arc<dyn Fn() -> Result<Box<dyn Transport>, NetError> + Send + Sync>;

#[cfg(feature = "iroh")]
pub fn iroh_factory<M: GameMessage>() -> TransportFactory {
    let config = IrohConfig::for_game::<M>();
    Arc::new(move || Ok(Box::new(IrohTransport::new(config)?) as Box<dyn Transport>))
}

pub fn loopback_factory(network: &LoopbackNetwork) -> TransportFactory {
    let network = network.clone();
    Arc::new(move || Ok(Box::new(network.endpoint()) as Box<dyn Transport>))
}
