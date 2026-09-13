use std::time::Duration;

use rsiot::components::{cmp_derive::*, shared_tasks::fieldbus_execution::FieldbusDiag};
use thermocouple::{prelude::*, KType};

use crate::msg::*;

pub fn cmp() -> Cmp<Msg, Buffer> {
    let config = Config {
        output_send: ConfigOutputSend::Periodic(Duration::from_millis(1000)),
        fn_input: |msg, buffer: &Buffer| {
            let buffer = match msg {
                Msg::MsgEspI2cMaster(msg) => match msg {
                    MsgEspI2cMaster::PcbTemperature(v) => msg_pcb_temperature(buffer, v),
                    MsgEspI2cMaster::Ch0(v) => msg_eps_i2c_master_ch0(buffer, v),
                    MsgEspI2cMaster::Ch1(v) => msg_eps_i2c_master_ch1(buffer, v),
                    MsgEspI2cMaster::Ch2(_) => return None,
                    MsgEspI2cMaster::Ch3(_) => return None,
                    MsgEspI2cMaster::Ch4(_) => return None,
                    MsgEspI2cMaster::Ch5(_) => return None,
                    MsgEspI2cMaster::Ch6(_) => return None,
                    MsgEspI2cMaster::Ch7(_) => return None,
                    MsgEspI2cMaster::Diag(v) => msg_eps_i2c_master_diag(buffer, v),
                },

                _ => return None,
            };
            Some(buffer)
        },
        fn_output: |buffer| {
            let module_error = !buffer.ads1115_0_init_completed
                || !buffer.tmp75_init_completed
                || buffer.ch0_out_of_range
                || buffer.ch1_out_of_range;

            Msg::MsgDerive(MsgDerive::AllData {
                module_error,
                ads1115_0_init_completed: buffer.ads1115_0_init_completed,
                ads1115_0_response_err_count: buffer.ads1115_0_response_err_count,
                tmp75_init_completed: buffer.tmp75_init_completed,
                tmp75_response_err_count: buffer.tmp75_response_err_count,
                ch0_voltage: buffer.ch0_voltage,
                ch0_temperature: buffer.ch0_temperature,
                ch0_out_of_range: buffer.ch0_out_of_range,
                ch1_voltage: buffer.ch1_voltage,
                ch1_temperature: buffer.ch1_temperature,
                ch1_out_of_range: buffer.ch1_out_of_range,
                pcb_temperature: buffer.pcb_temperature,
            })
        },
    };

    Cmp::new(config)
}

fn msg_pcb_temperature(buffer: &Buffer, v: &f64) -> Buffer {
    Buffer {
        pcb_temperature: *v,
        ..*buffer
    }
}

fn msg_eps_i2c_master_diag(buffer: &Buffer, v: &FieldbusDiag) -> Buffer {
    let tmp75 = v.devices_diag.get("TMP75 (0x4C)");
    let tmp75_init_completed = tmp75.is_some_and(|d| d.init_completed);
    let tmp75_response_err_count = tmp75.map_or(0, |d| d.response_err_count);

    let ads1115_0 = v.devices_diag.get("ADS1115 (0x48)");
    let ads1115_0_init_completed = ads1115_0.is_some_and(|d| d.init_completed);
    let ads1115_0_response_err_count = ads1115_0.map_or(0, |d| d.response_err_count);

    Buffer {
        ads1115_0_init_completed,
        ads1115_0_response_err_count,
        tmp75_init_completed,
        tmp75_response_err_count,
        ..*buffer
    }
}

fn msg_eps_i2c_master_ch0(buffer: &Buffer, v: &f64) -> Buffer {
    let tc = KType::new().with_reference_temperature(Celsius(buffer.pcb_temperature));

    let temperature: Result<Celsius, _> = tc.sense_temperature(Millivolts(*v * 1000.0));

    let (ch0_temperature, ch0_out_of_range) = match temperature {
        Ok(v) => (Some(v.0), false),
        Err(_) => (None, true),
    };

    Buffer {
        ch0_voltage: *v * 1000.0,
        ch0_temperature,
        ch0_out_of_range,
        ..*buffer
    }
}

fn msg_eps_i2c_master_ch1(buffer: &Buffer, v: &f64) -> Buffer {
    let tc = KType::new().with_reference_temperature(Celsius(buffer.pcb_temperature));

    let temperature: Result<Celsius, _> = tc.sense_temperature(Millivolts(*v * 1000.0));

    let (ch1_temperature, ch1_out_of_range) = match temperature {
        Ok(v) => (Some(v.0), false),
        Err(_) => (None, true),
    };

    Buffer {
        ch1_voltage: *v * 1000.0,
        ch1_temperature,
        ch1_out_of_range,
        ..*buffer
    }
}

#[derive(Clone, Default)]
pub struct Buffer {
    pub ads1115_0_init_completed: bool,
    pub ads1115_0_response_err_count: usize,
    pub tmp75_init_completed: bool,
    pub tmp75_response_err_count: usize,
    pub ch0_voltage: f64,
    pub ch0_temperature: Option<f64>,
    pub ch0_out_of_range: bool,
    pub ch1_voltage: f64,
    pub ch1_temperature: Option<f64>,
    pub ch1_out_of_range: bool,
    pub pcb_temperature: f64,
}

impl BufferBound for Buffer {}
