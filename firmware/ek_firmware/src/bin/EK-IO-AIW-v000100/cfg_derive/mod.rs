use std::time::Duration;

use rsiot::components::cmp_derive::*;
use smart_default::SmartDefault;

use crate::msg::*;

#[allow(clippy::collapsible_match)]
pub fn cmp() -> Cmp<Msg, Buffer> {
    let config = Config {
        output_send: ConfigOutputSend::Periodic(Duration::from_millis(1_000)),
        fn_input: |msg, _buffer| {
            let buffer = match msg {
                Msg::MsgEspSpiMaster(msg) => match msg {
                    MsgEspSpiMaster::Temperature(v) => Buffer { temperature: *v },
                    _ => return None,
                },

                _ => return None,
            };
            Some(buffer)
        },
        fn_output: |buffer| {
            Msg::MsgDerive(MsgDerive::ModuleStatus {
                temperature: buffer.temperature,
            })
        },
    };

    Cmp::new(config)
}

#[derive(Clone, SmartDefault)]
pub struct Buffer {
    #[default(273.15)]
    temperature: f64,
}

impl BufferBound for Buffer {}
