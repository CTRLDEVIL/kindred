use kindred_net::LoopbackNetwork;

use crate::two_copies::spec::{TwoCopiesSpec, TwoCopyPorts};

pub trait CopyLink {
    fn host_ticket(&mut self) -> Result<String, String>;

    fn join_ticket(&mut self, ticket: &str) -> Result<(), String>;

    fn game_port(&self) -> u16;
}

pub struct LinkedPair<L> {
    pub host: L,
    pub guest: L,
    pub ports: TwoCopyPorts,
}

pub fn open_linked_pair<L: CopyLink>(
    spec: &TwoCopiesSpec,
    mut open_on: impl FnMut(&LoopbackNetwork, &str) -> Result<L, String>,
) -> Result<LinkedPair<L>, String> {
    let network = LoopbackNetwork::new();
    let mut host = open_on(&network, spec.host_name)?;
    let mut guest = open_on(&network, spec.guest_name)?;
    let ticket = host.host_ticket()?;
    guest.join_ticket(&ticket)?;
    let ports = TwoCopyPorts {
        host: host.game_port(),
        guest: guest.game_port(),
    };
    Ok(LinkedPair { host, guest, ports })
}
