use std::time::Duration;

use esp_idf_svc::hal::{gpio::AnyIOPin, spi::Spi};
use rsiot::{components::cmp_esp_spi_master::*, executor::Component};
use rsiot_devices::spi::AD7193::{self, ChannelSelect};

use super::msg::*;

pub fn cmp<TSpi>(
    spi: TSpi,
    pin_miso: AnyIOPin<'static>,
    pin_mosi: AnyIOPin<'static>,
    pin_sck: AnyIOPin<'static>,
    pin_cs: AnyIOPin<'static>,
) -> Component<Config<Msg, TSpi>, Msg>
where
    TSpi: Spi + 'static,
{
    let ai4w_comm = ConfigDevicesCommSettings {
        pin_cs,
        baudrate: 1_000_000,
        spi_mode: ConfigDeviceSpiMode::Mode2,
    };

    let ai4w = AD7193::Device {
        channels: ChannelSelect {
            ch0: false,
            ch1: false,
            ch2: false,
            ch3: false,
            ch4: false,
            ch5: false,
            ch6: true,
            ch7: false,
            temp: true,
            short: false,
        },
        request_period: Duration::from_millis(100),
        fn_input: |_msg, _buffer| (),
        fn_output: |buffer| {
            let mut msgs = vec![];

            if let Some(v) = buffer.read_data.Ain1Ain2.take() {
                let msg = Msg::MsgEspSpiMaster(MsgEspSpiMaster::Ch1(v));
                msgs.push(msg);
            }

            if let Some(v) = buffer.read_data.Ain3Ain4.take() {
                let msg = Msg::MsgEspSpiMaster(MsgEspSpiMaster::Ch3(v));
                msgs.push(msg);
            }

            if let Some(v) = buffer.read_data.Ain5Ain6.take() {
                let msg = Msg::MsgEspSpiMaster(MsgEspSpiMaster::Ch0(v));
                msgs.push(msg);
            }

            if let Some(v) = buffer.read_data.Ain7Ain8.take() {
                let msg = Msg::MsgEspSpiMaster(MsgEspSpiMaster::Ch2(v));
                msgs.push(msg);
            }

            if let Some(v) = buffer.read_data.Temperature.take() {
                let msg = Msg::MsgEspSpiMaster(MsgEspSpiMaster::Temperature(v));
                msgs.push(msg);
            }

            msgs
        },
    };

    let config = Config {
        spi,
        pin_miso,
        pin_mosi,
        pin_sck,
        devices_comm_settings: vec![ai4w_comm],
        devices: vec![Box::new(ai4w)],
        fn_diag: |diag| Msg::MsgEspSpiMaster(MsgEspSpiMaster::Diag(diag.clone())),
        fn_diag_period: Duration::from_millis(1_000),
    };

    Cmp::new(config)
}
