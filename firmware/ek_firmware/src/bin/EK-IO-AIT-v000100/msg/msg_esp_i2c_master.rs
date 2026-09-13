use rsiot::{components::shared_tasks::fieldbus_execution::FieldbusDiag, message::MsgKey};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MsgEspI2cMaster {
    PcbTemperature(f64),
    Ch0(f64),
    Ch1(f64),
    Ch2(f64),
    Ch3(f64),
    Ch4(f64),
    Ch5(f64),
    Ch6(f64),
    Ch7(f64),
    Diag(FieldbusDiag),
}
