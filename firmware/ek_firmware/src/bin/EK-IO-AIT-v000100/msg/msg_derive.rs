use rsiot::message::MsgKey;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MsgDerive {
    AllData {
        module_error: bool,
        ads1115_0_init_completed: bool,
        ads1115_0_response_err_count: usize,
        tmp75_init_completed: bool,
        tmp75_response_err_count: usize,
        ch0_voltage: f64,
        ch0_temperature: Option<f64>,
        ch0_out_of_range: bool,
        ch1_voltage: f64,
        ch1_temperature: Option<f64>,
        ch1_out_of_range: bool,
        pcb_temperature: f64,
    },
}
