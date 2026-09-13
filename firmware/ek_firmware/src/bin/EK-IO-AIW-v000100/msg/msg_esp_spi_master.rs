use rsiot::{components::shared_tasks::fieldbus_execution::FieldbusDiag, message::MsgKey};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MsgEspSpiMaster {
    Ch0(f64),
    Ch1(f64),
    Ch2(f64),
    Ch3(f64),
    Temperature(f64),
    Diag(FieldbusDiag),
}
