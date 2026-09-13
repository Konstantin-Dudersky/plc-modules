use std::time::Duration;

use esp_idf_svc::hal::{gpio::AnyIOPin, i2c::I2c};
use rsiot::{components::cmp_esp_i2c_master::*, components_config::i2c_master::I2cAddress};
use rsiot_devices::i2c::{ADS1115, TMP75};

use crate::msg::*;

pub fn cmp<TI2c>(
    i2c: TI2c,
    pin_sda: AnyIOPin<'static>,
    pin_scl: AnyIOPin<'static>,
) -> Cmp<Msg, TI2c>
where
    TI2c: I2c + 'static,
{
    // Температура платы возле клеммника
    let tmp75 = TMP75::Device {
        address: I2cAddress::Direct { address: 0x4C },
        request_period: Duration::from_millis(1000),
        fn_output: |buffer| {
            let msg = Msg::MsgEspI2cMaster(MsgEspI2cMaster::PcbTemperature(
                buffer.read_data.temperature as f64,
            ));
            vec![msg]
        },
    };

    let ads1115_0 = ADS1115::Device {
        address: I2cAddress::Direct { address: 0x48 },
        request_period: Duration::from_millis(250),
        data_rate: ADS1115::ConfigDr::_8SPS,
        mux_ain0_ain1: Some(ADS1115::ConfigPga::_0p256),
        mux_ain0_ain3: None,
        mux_ain1_ain3: None,
        mux_ain2_ain3: Some(ADS1115::ConfigPga::_0p256),
        mux_ain0_gnd: None,
        mux_ain1_gnd: None,
        mux_ain2_gnd: None,
        mux_ain3_gnd: None,
        fn_output: |buffer| {
            let msg_ch0 = Msg::MsgEspI2cMaster(MsgEspI2cMaster::Ch0(buffer.read_data.ain2_ain3));
            let msg_ch1 = Msg::MsgEspI2cMaster(MsgEspI2cMaster::Ch1(buffer.read_data.ain0_ain1));
            vec![msg_ch0, msg_ch1]
        },
    };

    let config = Config {
        i2c,
        sda: pin_sda,
        scl: pin_scl,
        baudrate: ConfigBaudrate::Fast,
        pullup_enable: false,
        timeout: Duration::from_millis(20),
        devices: vec![Box::new(ads1115_0), Box::new(tmp75)],
        fn_diag: |diag| Msg::MsgEspI2cMaster(MsgEspI2cMaster::Diag(diag.clone())),
        fn_diag_period: Duration::from_millis(1000),
    };

    Cmp::new(config)
}
