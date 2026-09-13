use std::time::Duration;

use anyhow::bail;
use ek_firmware::can_msg;
use esp_idf_svc::hal::{can::CAN, gpio::AnyIOPin};
use rsiot::{
    components::cmp_esp_can::*,
    components_config::can_general::{CanFilter, CanFrame, CanSettings, CanSettingsBitrate},
};

use crate::msg::*;
use crate::Stg;

pub fn cmp(
    stg: Stg,
    can: CAN<'static>,
    pin_can_tx: AnyIOPin<'static>,
    pin_can_rx: AnyIOPin<'static>,
) -> Cmp<Msg, impl Fn(&Msg) -> anyhow::Result<Option<Vec<CanFrame>>>>
where
{
    let config = Config {
        can,
        pin_tx: pin_can_tx,
        pin_rx: pin_can_rx,
        can_settings: CanSettings {
            bitrate: CanSettingsBitrate::Standard {
                bitrate: 1_000_000,
                sample_point: None,
            },
            ..CanSettings::default()
        },
        fn_input: move |msg: &Msg| {
            let frames = match msg {
                Msg::MsgDerive(msg) => match msg {
                    MsgDerive::AllData {
                        module_error: _,
                        ads1115_0_init_completed,
                        ads1115_0_response_err_count,
                        tmp75_init_completed,
                        tmp75_response_err_count,
                        ch0_voltage,
                        ch0_temperature,
                        ch0_out_of_range,
                        ch1_voltage,
                        ch1_temperature,
                        ch1_out_of_range,
                        pcb_temperature,
                    } => {
                        let msg_ch0 = can_msg::EkioAitChannelStatus::new(
                            stg.module_address,
                            0,
                            can_msg::EkioAitChannelStatusTcType::K,
                            ch0_temperature.unwrap_or_default() as f32,
                            *ch0_voltage as f32,
                            *pcb_temperature as f32,
                            *ch0_out_of_range,
                        )?;

                        let msg_ch1 = can_msg::EkioAitChannelStatus::new(
                            stg.module_address,
                            1,
                            can_msg::EkioAitChannelStatusTcType::K,
                            ch1_temperature.unwrap_or_default() as f32,
                            *ch1_voltage as f32,
                            *pcb_temperature as f32,
                            *ch1_out_of_range,
                        )?;

                        let msg_status = can_msg::EkioAitModuleStatus::new(
                            stg.module_address,
                            *ads1115_0_init_completed,
                            false,
                            false,
                            false,
                            *tmp75_init_completed,
                            false,
                            (ads1115_0_response_err_count % 16) as u8,
                            (tmp75_response_err_count % 16) as u8,
                        )?;

                        vec![msg_ch0.into(), msg_ch1.into(), msg_status.into()]
                    }
                },

                Msg::MsgInjectSingle(msg) => match msg {
                    MsgInjectSingle::Started(()) => {
                        let msg = can_msg::EkModuleStarted::new(
                            0,
                            can_msg::EkModuleStartedModuleType::EkioAit,
                        )?;
                        vec![msg.into()]
                    }
                },

                _ => return Ok(None),
            };
            Ok(Some(frames))
        },
        fn_output: |frame| {
            let id: embedded_can::Id = frame
                .id()
                .try_into()
                .map_err(|e| anyhow::anyhow!("Error parsing CAN message: {:?}; {}", frame, e))?;
            let data = frame.data();

            let data = can_msg::Messages::from_can_message(id, data);

            let data = match data {
                Ok(data) => data,
                Err(e) => {
                    bail!("Error parsing CAN message: {:?}; {}", frame, e);
                }
            };

            let msgs = match data {
                can_msg::Messages::EkWatchdog(_) => {
                    let msg = Msg::MsgEspCan(MsgEspCan::ControllerWatchdog(()));
                    tracing::info!("Watchdog");
                    vec![msg]
                }

                _ => return Ok(None),
            };

            Ok(Some(msgs))
        },
        period: Duration::from_millis(1_000),
        filters: vec![CanFilter::Extended {
            id: 0x00_00_01_00,
            mask: 0x00_00_FF_00,
        }],
    };

    Cmp::new(config)
}
