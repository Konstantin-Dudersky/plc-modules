use std::time::Duration;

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
                Msg::MsgEspSpiMaster(msg) => match msg {
                    MsgEspSpiMaster::Ch0(v) => {
                        let msg_ch0 =
                            can_msg::EkioAiwChannelStatus::new(stg.module_address, 0, *v as f32)?;

                        vec![msg_ch0.into()]
                    }
                    MsgEspSpiMaster::Ch1(v) => {
                        let msg_ch1 =
                            can_msg::EkioAiwChannelStatus::new(stg.module_address, 1, *v as f32)?;

                        vec![msg_ch1.into()]
                    }
                    MsgEspSpiMaster::Ch2(v) => {
                        let msg_ch2 =
                            can_msg::EkioAiwChannelStatus::new(stg.module_address, 2, *v as f32)?;

                        vec![msg_ch2.into()]
                    }
                    MsgEspSpiMaster::Ch3(v) => {
                        let msg_ch3 =
                            can_msg::EkioAiwChannelStatus::new(stg.module_address, 3, *v as f32)?;

                        vec![msg_ch3.into()]
                    }
                    _ => vec![],
                },

                Msg::MsgDerive(msg) => match msg {
                    MsgDerive::ModuleStatus { temperature } => {
                        let msg = can_msg::EkioAiwModuleStatus::new(
                            stg.module_address,
                            *temperature as f32 - 273.15,
                        )?;
                        vec![msg.into()]
                    }
                },

                Msg::MsgInjectSingle(msg) => match msg {
                    MsgInjectSingle::Started(()) => {
                        let msg = can_msg::EkModuleStarted::new(
                            0,
                            can_msg::EkModuleStartedModuleType::EkioAiw,
                        )?;
                        vec![msg.into()]
                    }
                },

                _ => return Ok(None),
            };
            Ok(Some(frames))
        },
        fn_output: |_frame| Ok(Some(vec![])),
        period: Duration::from_millis(1_000),
        filters: vec![CanFilter::Extended {
            id: 0x00_00_01_00,
            mask: 0x00_00_FF_00,
        }],
    };

    Cmp::new(config)
}
