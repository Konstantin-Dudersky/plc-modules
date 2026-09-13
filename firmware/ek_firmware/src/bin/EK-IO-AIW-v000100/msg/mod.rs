mod msg_derive;
mod msg_esp_spi_master;
mod msg_inject_periodic;
mod msg_inject_single;

use rsiot::message::{MsgDataBound, MsgKey};
use serde::{Deserialize, Serialize};

pub use {
    msg_derive::MsgDerive, msg_esp_spi_master::MsgEspSpiMaster,
    msg_inject_periodic::MsgInjectPeriodic, msg_inject_single::MsgInjectSingle,
};

#[allow(clippy::enum_variant_names)]
#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum Msg {
    MsgEspSpiMaster(MsgEspSpiMaster),
    MsgInjectPeriodic(MsgInjectPeriodic),
    MsgInjectSingle(MsgInjectSingle),
    MsgDerive(MsgDerive),
}

impl MsgDataBound for Msg {}
