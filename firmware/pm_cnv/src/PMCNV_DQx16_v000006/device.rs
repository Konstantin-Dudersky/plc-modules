use std::{fmt::Debug, time::Duration};

use async_trait::async_trait;
use rsiot::{
    components_config::{
        i2c_master::{FieldbusRequest, FieldbusResponse, I2cAddress},
        master_device::{self, DeviceBase, DeviceTrait, FieldbusDiagMsg, ResponseResult},
    },
    executor::MsgBusInput,
    message::{Message, MsgDataBound},
};
use tokio::sync::mpsc;

use crate::chips::mcp23017::MCP23017;

use super::{Buffer, DEVICE_NAME, request_kind::RequestKind};

#[derive(Debug)]
pub struct Device<TMsg>
where
    TMsg: MsgDataBound,
{
    pub address: I2cAddress,
    pub fn_input: fn(&TMsg, &mut Buffer),
}

#[async_trait]
impl<TMsg> DeviceTrait<TMsg, FieldbusRequest, FieldbusResponse> for Device<TMsg>
where
    Self: Debug + Send + Sync,
    TMsg: MsgDataBound + 'static,
{
    async fn spawn(
        self: Box<Self>,
        ch_rx_msgbus_to_device: MsgBusInput<TMsg>,
        ch_tx_device_to_fieldbus: mpsc::Sender<FieldbusRequest>,
        ch_rx_fieldbus_to_device: mpsc::Receiver<FieldbusResponse>,
        ch_tx_device_to_msgbus: mpsc::Sender<Message<TMsg>>,
        ch_tx_device_to_diag: mpsc::Sender<FieldbusDiagMsg>,
    ) -> master_device::Result<()> {
        let device: DeviceBase<TMsg, FieldbusRequest, FieldbusResponse, Buffer> = DeviceBase {
            fn_init_requests,
            periodic_requests: vec![],
            fn_msgs_to_buffer: self.fn_input,
            buffer_to_request_period: Duration::from_millis(1000),
            fn_buffer_to_request,
            fn_response_to_buffer,
            fn_buffer_to_msgs: |_| vec![],
            buffer_default: Buffer {
                address: self.address,
                ..Default::default()
            },
        };
        device
            .spawn(
                format!("{} ({:x?})", DEVICE_NAME, self.address),
                ch_rx_msgbus_to_device,
                ch_tx_device_to_fieldbus,
                ch_rx_fieldbus_to_device,
                ch_tx_device_to_msgbus,
                ch_tx_device_to_diag,
            )
            .await?;
        Err(master_device::Error::EndExecution)
    }
}

pub fn fn_init_requests(buffer: &Buffer) -> Vec<FieldbusRequest> {
    vec![FieldbusRequest::new(
        buffer.address,
        RequestKind::Init,
        vec![MCP23017::write_iodir_a(0x00), MCP23017::write_iodir_b(0x00)],
    )]
}

pub fn fn_buffer_to_request(buffer: &mut Buffer) -> Result<Vec<FieldbusRequest>, anyhow::Error> {
    let reg_a = buffer.write.reg_a();
    let reg_b = buffer.write.reg_b();
    Ok(vec![FieldbusRequest::new(
        buffer.address,
        RequestKind::SetOutputs,
        vec![MCP23017::write_gpio_a(reg_a), MCP23017::write_gpio_b(reg_b)],
    )])
}

pub fn fn_response_to_buffer(
    response: FieldbusResponse,
    _buffer: &mut Buffer,
) -> anyhow::Result<ResponseResult> {
    let _ = match response.payload {
        Ok(payload) => payload,
        Err(err) => {
            return ResponseResult::error(err);
        }
    };

    let kind: RequestKind = response.request_kind.try_into()?;

    match kind {
        RequestKind::Init => ResponseResult::ok_init_completed(),
        RequestKind::SetOutputs => ResponseResult::ok(),
    }
}
