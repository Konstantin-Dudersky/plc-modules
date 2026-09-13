use embedded_can::{Frame, Id, StandardId, ExtendedId};
use bitvec::prelude::*;
use core::convert::TryFrom;
#[derive(Debug, Clone)]
pub enum CanError {
    UnknownFrameId,
    UnknownMuxValue,
    InvalidPayloadSize,
    InvalidFrameId,
    ValueOutOfRange,
    InvalidEnumValue,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AitMeasch0TcTypeEnum {
    K,
    J,
    N,
    R,
    S,
    B,
    T,
    E,
}
impl TryFrom<u8> for AitMeasch0TcTypeEnum {
    type Error = CanError;
    fn try_from(val: u8) -> Result<Self, CanError> {
        Ok(
            match val {
                0u8 => AitMeasch0TcTypeEnum::K,
                1u8 => AitMeasch0TcTypeEnum::J,
                2u8 => AitMeasch0TcTypeEnum::N,
                3u8 => AitMeasch0TcTypeEnum::R,
                4u8 => AitMeasch0TcTypeEnum::S,
                5u8 => AitMeasch0TcTypeEnum::B,
                6u8 => AitMeasch0TcTypeEnum::T,
                7u8 => AitMeasch0TcTypeEnum::E,
                _ => return Err(CanError::InvalidEnumValue),
            },
        )
    }
}
impl From<AitMeasch0TcTypeEnum> for u8 {
    fn from(val: AitMeasch0TcTypeEnum) -> Self {
        match val {
            AitMeasch0TcTypeEnum::K => 0u8,
            AitMeasch0TcTypeEnum::J => 1u8,
            AitMeasch0TcTypeEnum::N => 2u8,
            AitMeasch0TcTypeEnum::R => 3u8,
            AitMeasch0TcTypeEnum::S => 4u8,
            AitMeasch0TcTypeEnum::B => 5u8,
            AitMeasch0TcTypeEnum::T => 6u8,
            AitMeasch0TcTypeEnum::E => 7u8,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AitMeasch1TcTypeEnum {
    K,
    J,
    N,
    R,
    S,
    B,
    T,
    E,
}
impl TryFrom<u8> for AitMeasch1TcTypeEnum {
    type Error = CanError;
    fn try_from(val: u8) -> Result<Self, CanError> {
        Ok(
            match val {
                0u8 => AitMeasch1TcTypeEnum::K,
                1u8 => AitMeasch1TcTypeEnum::J,
                2u8 => AitMeasch1TcTypeEnum::N,
                3u8 => AitMeasch1TcTypeEnum::R,
                4u8 => AitMeasch1TcTypeEnum::S,
                5u8 => AitMeasch1TcTypeEnum::B,
                6u8 => AitMeasch1TcTypeEnum::T,
                7u8 => AitMeasch1TcTypeEnum::E,
                _ => return Err(CanError::InvalidEnumValue),
            },
        )
    }
}
impl From<AitMeasch1TcTypeEnum> for u8 {
    fn from(val: AitMeasch1TcTypeEnum) -> Self {
        match val {
            AitMeasch1TcTypeEnum::K => 0u8,
            AitMeasch1TcTypeEnum::J => 1u8,
            AitMeasch1TcTypeEnum::N => 2u8,
            AitMeasch1TcTypeEnum::R => 3u8,
            AitMeasch1TcTypeEnum::S => 4u8,
            AitMeasch1TcTypeEnum::B => 5u8,
            AitMeasch1TcTypeEnum::T => 6u8,
            AitMeasch1TcTypeEnum::E => 7u8,
        }
    }
}
pub trait GeneratedCanMessage<const LEN: usize>: Sized {
    fn try_from_frame(frame: &impl Frame) -> Result<Self, CanError>;
    fn encode(&self) -> [u8; LEN];
}
#[derive(Debug, Clone)]
pub enum Msg {
    AitStatus(AitStatusMsg),
    AitMeas(AitMeasMsg),
    AivStatus(AivStatusMsg),
    Aiw(AiwMsg),
    DiStatus(DiStatusMsg),
    Llp(LlpMsg),
    RqControl(RqControlMsg),
}
impl Msg {
    fn try_from(frame: &impl Frame) -> Result<Self, CanError> {
        let result = match frame.id() {
            AitStatusMsg::ID => Msg::AitStatus(AitStatusMsg::try_from_frame(frame)?),
            AitMeasMsg::ID => Msg::AitMeas(AitMeasMsg::try_from_frame(frame)?),
            AivStatusMsg::ID => Msg::AivStatus(AivStatusMsg::try_from_frame(frame)?),
            AiwMsg::ID => Msg::Aiw(AiwMsg::try_from_frame(frame)?),
            DiStatusMsg::ID => Msg::DiStatus(DiStatusMsg::try_from_frame(frame)?),
            LlpMsg::ID => Msg::Llp(LlpMsg::try_from_frame(frame)?),
            RqControlMsg::ID => Msg::RqControl(RqControlMsg::try_from_frame(frame)?),
            _ => return Err(CanError::UnknownFrameId),
        };
        Ok(result)
    }
}
///AIT_status
///- ID: Standard 48 (0x30)
///- Size: 8 bytes
///- Transmitter: VectorXXX
#[derive(Debug, Clone)]
pub struct AitStatusMsg {
    data: [u8; 8usize],
}
impl AitStatusMsg {
    pub const ID: Id = Id::Standard(unsafe { StandardId::new_unchecked(48u16) });
    pub const LEN: usize = 8usize;
    pub fn new() -> Result<Self, CanError> {
        let mut msg = Self { data: [0u8; Self::LEN] };
        Ok(msg)
    }
}
impl GeneratedCanMessage<{ Self::LEN }> for AitStatusMsg {
    fn try_from_frame(frame: &impl Frame) -> Result<Self, CanError> {
        if frame.data().len() < Self::LEN {
            return Err(CanError::InvalidPayloadSize);
        }
        if frame.id() != Self::ID {
            return Err(CanError::InvalidFrameId);
        }
        let mut buf = [0u8; Self::LEN];
        buf.copy_from_slice(&frame.data()[..Self::LEN]);
        Ok(Self { data: buf })
    }
    fn encode(&self) -> [u8; Self::LEN] {
        self.data
    }
}
///AIT_meas
///- ID: Standard 49 (0x31)
///- Size: 8 bytes
///- Transmitter: VectorXXX
#[derive(Debug, Clone)]
pub struct AitMeasMsg {
    data: [u8; 8usize],
}
impl AitMeasMsg {
    pub const ID: Id = Id::Standard(unsafe { StandardId::new_unchecked(49u16) });
    pub const LEN: usize = 8usize;
    pub fn new(
        address: u8,
        ch0_offset: u8,
        ch0_tc_type: AitMeasch0TcTypeEnum,
        ch0_value: f32,
        ch0_status: u8,
        ch1_tc_type: AitMeasch1TcTypeEnum,
        ch1_value: f32,
        ch1_status: u8,
    ) -> Result<Self, CanError> {
        let mut msg = Self { data: [0u8; Self::LEN] };
        msg.set_address(address)?;
        msg.set_ch0_offset(ch0_offset)?;
        msg.set_ch0_tc_type(ch0_tc_type)?;
        msg.set_ch0_value(ch0_value)?;
        msg.set_ch0_status(ch0_status)?;
        msg.set_ch1_tc_type(ch1_tc_type)?;
        msg.set_ch1_value(ch1_value)?;
        msg.set_ch1_status(ch1_status)?;
        Ok(msg)
    }
    ///address
    ///- Min: 0
    ///- Max: 255
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 0
    ///- Size: 8 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn address(&self) -> u8 {
        let raw_address = self.data.view_bits::<Lsb0>()[0usize..8usize].load_le::<u8>();
        (raw_address as u8).saturating_mul(1u8).saturating_add(0u8)
    }
    ///ch0_offset
    ///- Min: 0
    ///- Max: 15
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 8
    ///- Size: 4 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    ///
    ///Offset of channel in this message
    pub fn ch0_offset(&self) -> u8 {
        let raw_ch0_offset = self
            .data
            .view_bits::<Lsb0>()[8usize..12usize]
            .load_le::<u8>();
        (raw_ch0_offset as u8).saturating_mul(1u8).saturating_add(0u8)
    }
    ///ch0_tc_type
    ///- Min: 0
    ///- Max: 15
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 12
    ///- Size: 4 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch0_tc_type(&self) -> Result<AitMeasch0TcTypeEnum, CanError> {
        let raw_ch0_tc_type = self
            .data
            .view_bits::<Lsb0>()[12usize..16usize]
            .load_le::<u8>();
        Ok(AitMeasch0TcTypeEnum::try_from(raw_ch0_tc_type as u8)?)
    }
    ///ch0_value
    ///- Min: -300
    ///- Max: 2000
    ///- Unit: deg
    ///- Receivers: VectorXXX
    ///- Start bit: 16
    ///- Size: 18 bits
    ///- Factor: 0.01
    ///- Offset: -300
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch0_value(&self) -> f32 {
        let raw_ch0_value = self
            .data
            .view_bits::<Lsb0>()[16usize..34usize]
            .load_le::<u32>();
        (raw_ch0_value as f32) * (0.01f32) + (-300f32)
    }
    ///ch0_status
    ///- Min: 0
    ///- Max: 15
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 34
    ///- Size: 4 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch0_status(&self) -> u8 {
        let raw_ch0_status = self
            .data
            .view_bits::<Lsb0>()[34usize..38usize]
            .load_le::<u8>();
        (raw_ch0_status as u8).saturating_mul(1u8).saturating_add(0u8)
    }
    ///ch1_tc_type
    ///- Min: 0
    ///- Max: 15
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 38
    ///- Size: 4 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch1_tc_type(&self) -> Result<AitMeasch1TcTypeEnum, CanError> {
        let raw_ch1_tc_type = self
            .data
            .view_bits::<Lsb0>()[38usize..42usize]
            .load_le::<u8>();
        Ok(AitMeasch1TcTypeEnum::try_from(raw_ch1_tc_type as u8)?)
    }
    ///ch1_value
    ///- Min: -300
    ///- Max: 2000
    ///- Unit: deg
    ///- Receivers: VectorXXX
    ///- Start bit: 42
    ///- Size: 18 bits
    ///- Factor: 0.01
    ///- Offset: -300
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch1_value(&self) -> f32 {
        let raw_ch1_value = self
            .data
            .view_bits::<Lsb0>()[42usize..60usize]
            .load_le::<u32>();
        (raw_ch1_value as f32) * (0.01f32) + (-300f32)
    }
    ///ch1_status
    ///- Min: 0
    ///- Max: 15
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 60
    ///- Size: 4 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch1_status(&self) -> u8 {
        let raw_ch1_status = self
            .data
            .view_bits::<Lsb0>()[60usize..64usize]
            .load_le::<u8>();
        (raw_ch1_status as u8).saturating_mul(1u8).saturating_add(0u8)
    }
    ///Set value of address
    ///- Min: 0
    ///- Max: 255
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        let raw_value = value
            .checked_sub(0u8)
            .and_then(|v| v.checked_div(1u8))
            .ok_or(CanError::ValueOutOfRange)? as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[0usize..8usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch0_offset
    ///- Min: 0
    ///- Max: 15
    ///
    ///Offset of channel in this message
    pub fn set_ch0_offset(&mut self, value: u8) -> Result<(), CanError> {
        if value > 15u8 {
            return Err(CanError::ValueOutOfRange);
        }
        let raw_value = value
            .checked_sub(0u8)
            .and_then(|v| v.checked_div(1u8))
            .ok_or(CanError::ValueOutOfRange)? as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[8usize..12usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch0_tc_type
    ///- Min: 0
    ///- Max: 15
    pub fn set_ch0_tc_type(
        &mut self,
        value: AitMeasch0TcTypeEnum,
    ) -> Result<(), CanError> {
        let raw_value = u8::from(value);
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[12usize..16usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch0_value
    ///- Min: -300
    ///- Max: 2000
    pub fn set_ch0_value(&mut self, value: f32) -> Result<(), CanError> {
        if value < -300f32 || value > 2000f32 {
            return Err(CanError::ValueOutOfRange);
        }
        let raw_value = ((value - (-300f32)) / (0.01f32)) as u32;
        let storage_value = raw_value as u32;
        self.data.view_bits_mut::<Lsb0>()[16usize..34usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch0_status
    ///- Min: 0
    ///- Max: 15
    pub fn set_ch0_status(&mut self, value: u8) -> Result<(), CanError> {
        if value > 15u8 {
            return Err(CanError::ValueOutOfRange);
        }
        let raw_value = value
            .checked_sub(0u8)
            .and_then(|v| v.checked_div(1u8))
            .ok_or(CanError::ValueOutOfRange)? as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[34usize..38usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch1_tc_type
    ///- Min: 0
    ///- Max: 15
    pub fn set_ch1_tc_type(
        &mut self,
        value: AitMeasch1TcTypeEnum,
    ) -> Result<(), CanError> {
        let raw_value = u8::from(value);
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[38usize..42usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch1_value
    ///- Min: -300
    ///- Max: 2000
    pub fn set_ch1_value(&mut self, value: f32) -> Result<(), CanError> {
        if value < -300f32 || value > 2000f32 {
            return Err(CanError::ValueOutOfRange);
        }
        let raw_value = ((value - (-300f32)) / (0.01f32)) as u32;
        let storage_value = raw_value as u32;
        self.data.view_bits_mut::<Lsb0>()[42usize..60usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch1_status
    ///- Min: 0
    ///- Max: 15
    pub fn set_ch1_status(&mut self, value: u8) -> Result<(), CanError> {
        if value > 15u8 {
            return Err(CanError::ValueOutOfRange);
        }
        let raw_value = value
            .checked_sub(0u8)
            .and_then(|v| v.checked_div(1u8))
            .ok_or(CanError::ValueOutOfRange)? as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[60usize..64usize].store_le(storage_value);
        Ok(())
    }
}
impl GeneratedCanMessage<{ Self::LEN }> for AitMeasMsg {
    fn try_from_frame(frame: &impl Frame) -> Result<Self, CanError> {
        if frame.data().len() < Self::LEN {
            return Err(CanError::InvalidPayloadSize);
        }
        if frame.id() != Self::ID {
            return Err(CanError::InvalidFrameId);
        }
        let mut buf = [0u8; Self::LEN];
        buf.copy_from_slice(&frame.data()[..Self::LEN]);
        Ok(Self { data: buf })
    }
    fn encode(&self) -> [u8; Self::LEN] {
        self.data
    }
}
///AIV_status
///- ID: Standard 64 (0x40)
///- Size: 8 bytes
///- Transmitter: VectorXXX
#[derive(Debug, Clone)]
pub struct AivStatusMsg {
    data: [u8; 8usize],
}
impl AivStatusMsg {
    pub const ID: Id = Id::Standard(unsafe { StandardId::new_unchecked(64u16) });
    pub const LEN: usize = 8usize;
    pub fn new(address: u8, channel: u8, value: i32) -> Result<Self, CanError> {
        let mut msg = Self { data: [0u8; Self::LEN] };
        msg.set_address(address)?;
        msg.set_channel(channel)?;
        msg.set_value(value)?;
        Ok(msg)
    }
    ///address
    ///- Min: 0
    ///- Max: 255
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 0
    ///- Size: 8 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn address(&self) -> u8 {
        let raw_address = self.data.view_bits::<Lsb0>()[0usize..8usize].load_le::<u8>();
        (raw_address as u8).saturating_mul(1u8).saturating_add(0u8)
    }
    ///channel
    ///- Min: 0
    ///- Max: 15
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 8
    ///- Size: 4 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn channel(&self) -> u8 {
        let raw_channel = self.data.view_bits::<Lsb0>()[8usize..12usize].load_le::<u8>();
        (raw_channel as u8).saturating_mul(1u8).saturating_add(0u8)
    }
    ///value
    ///- Min: 0
    ///- Max: 0
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 16
    ///- Size: 32 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: signed
    pub fn value(&self) -> i32 {
        let raw_value = self.data.view_bits::<Lsb0>()[16usize..48usize].load_le::<i32>();
        (raw_value as i32).saturating_mul(1i32).saturating_add(0i32)
    }
    ///Set value of address
    ///- Min: 0
    ///- Max: 255
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        let raw_value = value
            .checked_sub(0u8)
            .and_then(|v| v.checked_div(1u8))
            .ok_or(CanError::ValueOutOfRange)? as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[0usize..8usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of channel
    ///- Min: 0
    ///- Max: 15
    pub fn set_channel(&mut self, value: u8) -> Result<(), CanError> {
        if value > 15u8 {
            return Err(CanError::ValueOutOfRange);
        }
        let raw_value = value
            .checked_sub(0u8)
            .and_then(|v| v.checked_div(1u8))
            .ok_or(CanError::ValueOutOfRange)? as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[8usize..12usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of value
    ///- Min: 0
    ///- Max: 0
    pub fn set_value(&mut self, value: i32) -> Result<(), CanError> {
        if value < 0i32 || value > 0i32 {
            return Err(CanError::ValueOutOfRange);
        }
        let raw_value = value
            .checked_sub(0i32)
            .and_then(|v| v.checked_div(1i32))
            .ok_or(CanError::ValueOutOfRange)? as i32;
        let storage_value = u32::from_ne_bytes(raw_value.to_ne_bytes());
        self.data.view_bits_mut::<Lsb0>()[16usize..48usize].store_le(storage_value);
        Ok(())
    }
}
impl GeneratedCanMessage<{ Self::LEN }> for AivStatusMsg {
    fn try_from_frame(frame: &impl Frame) -> Result<Self, CanError> {
        if frame.data().len() < Self::LEN {
            return Err(CanError::InvalidPayloadSize);
        }
        if frame.id() != Self::ID {
            return Err(CanError::InvalidFrameId);
        }
        let mut buf = [0u8; Self::LEN];
        buf.copy_from_slice(&frame.data()[..Self::LEN]);
        Ok(Self { data: buf })
    }
    fn encode(&self) -> [u8; Self::LEN] {
        self.data
    }
}
///AIW
///- ID: Standard 80 (0x50)
///- Size: 8 bytes
///- Transmitter: VectorXXX
#[derive(Debug, Clone)]
pub struct AiwMsg {
    data: [u8; 8usize],
}
impl AiwMsg {
    pub const ID: Id = Id::Standard(unsafe { StandardId::new_unchecked(80u16) });
    pub const LEN: usize = 8usize;
    pub fn new(address: u8, channel: u8, value: u32) -> Result<Self, CanError> {
        let mut msg = Self { data: [0u8; Self::LEN] };
        msg.set_address(address)?;
        msg.set_channel(channel)?;
        msg.set_value(value)?;
        Ok(msg)
    }
    ///address
    ///- Min: 0
    ///- Max: 255
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 0
    ///- Size: 8 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn address(&self) -> u8 {
        let raw_address = self.data.view_bits::<Lsb0>()[0usize..8usize].load_le::<u8>();
        (raw_address as u8).saturating_mul(1u8).saturating_add(0u8)
    }
    ///channel
    ///- Min: 0
    ///- Max: 15
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 8
    ///- Size: 4 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn channel(&self) -> u8 {
        let raw_channel = self.data.view_bits::<Lsb0>()[8usize..12usize].load_le::<u8>();
        (raw_channel as u8).saturating_mul(1u8).saturating_add(0u8)
    }
    ///value
    ///- Min: 0
    ///- Max: 0
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 16
    ///- Size: 32 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn value(&self) -> u32 {
        let raw_value = self.data.view_bits::<Lsb0>()[16usize..48usize].load_le::<u32>();
        (raw_value as u32).saturating_mul(1u32).saturating_add(0u32)
    }
    ///Set value of address
    ///- Min: 0
    ///- Max: 255
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        let raw_value = value
            .checked_sub(0u8)
            .and_then(|v| v.checked_div(1u8))
            .ok_or(CanError::ValueOutOfRange)? as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[0usize..8usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of channel
    ///- Min: 0
    ///- Max: 15
    pub fn set_channel(&mut self, value: u8) -> Result<(), CanError> {
        if value > 15u8 {
            return Err(CanError::ValueOutOfRange);
        }
        let raw_value = value
            .checked_sub(0u8)
            .and_then(|v| v.checked_div(1u8))
            .ok_or(CanError::ValueOutOfRange)? as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[8usize..12usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of value
    ///- Min: 0
    ///- Max: 0
    pub fn set_value(&mut self, value: u32) -> Result<(), CanError> {
        if value > 0u32 {
            return Err(CanError::ValueOutOfRange);
        }
        let raw_value = value
            .checked_sub(0u32)
            .and_then(|v| v.checked_div(1u32))
            .ok_or(CanError::ValueOutOfRange)? as u32;
        let storage_value = raw_value as u32;
        self.data.view_bits_mut::<Lsb0>()[16usize..48usize].store_le(storage_value);
        Ok(())
    }
}
impl GeneratedCanMessage<{ Self::LEN }> for AiwMsg {
    fn try_from_frame(frame: &impl Frame) -> Result<Self, CanError> {
        if frame.data().len() < Self::LEN {
            return Err(CanError::InvalidPayloadSize);
        }
        if frame.id() != Self::ID {
            return Err(CanError::InvalidFrameId);
        }
        let mut buf = [0u8; Self::LEN];
        buf.copy_from_slice(&frame.data()[..Self::LEN]);
        Ok(Self { data: buf })
    }
    fn encode(&self) -> [u8; Self::LEN] {
        self.data
    }
}
///DI_status
///- ID: Standard 16 (0x10)
///- Size: 5 bytes
///- Transmitter: pmio_dix32
#[derive(Debug, Clone)]
pub struct DiStatusMsg {
    data: [u8; 5usize],
}
impl DiStatusMsg {
    pub const ID: Id = Id::Standard(unsafe { StandardId::new_unchecked(16u16) });
    pub const LEN: usize = 5usize;
    pub fn new(
        address: u8,
        ch00: bool,
        ch01: bool,
        ch02: bool,
        ch03: bool,
        ch04: bool,
        ch05: bool,
        ch06: bool,
        ch07: bool,
        ch08: bool,
        ch09: bool,
        ch10: bool,
        ch11: bool,
        ch12: bool,
        ch13: bool,
        ch14: bool,
        ch15: bool,
        ch16: bool,
        ch17: bool,
        ch18: bool,
        ch19: bool,
        ch20: bool,
        ch21: bool,
        ch22: bool,
        ch23: bool,
        ch24: bool,
        ch25: bool,
        ch26: bool,
        ch27: bool,
        ch28: bool,
        ch29: bool,
        ch30: bool,
        ch31: bool,
    ) -> Result<Self, CanError> {
        let mut msg = Self { data: [0u8; Self::LEN] };
        msg.set_address(address)?;
        msg.set_ch00(ch00)?;
        msg.set_ch01(ch01)?;
        msg.set_ch02(ch02)?;
        msg.set_ch03(ch03)?;
        msg.set_ch04(ch04)?;
        msg.set_ch05(ch05)?;
        msg.set_ch06(ch06)?;
        msg.set_ch07(ch07)?;
        msg.set_ch08(ch08)?;
        msg.set_ch09(ch09)?;
        msg.set_ch10(ch10)?;
        msg.set_ch11(ch11)?;
        msg.set_ch12(ch12)?;
        msg.set_ch13(ch13)?;
        msg.set_ch14(ch14)?;
        msg.set_ch15(ch15)?;
        msg.set_ch16(ch16)?;
        msg.set_ch17(ch17)?;
        msg.set_ch18(ch18)?;
        msg.set_ch19(ch19)?;
        msg.set_ch20(ch20)?;
        msg.set_ch21(ch21)?;
        msg.set_ch22(ch22)?;
        msg.set_ch23(ch23)?;
        msg.set_ch24(ch24)?;
        msg.set_ch25(ch25)?;
        msg.set_ch26(ch26)?;
        msg.set_ch27(ch27)?;
        msg.set_ch28(ch28)?;
        msg.set_ch29(ch29)?;
        msg.set_ch30(ch30)?;
        msg.set_ch31(ch31)?;
        Ok(msg)
    }
    ///address
    ///- Min: 0
    ///- Max: 255
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 0
    ///- Size: 8 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    ///
    ///Module address
    pub fn address(&self) -> u8 {
        let raw_address = self.data.view_bits::<Lsb0>()[0usize..8usize].load_le::<u8>();
        (raw_address as u8).saturating_mul(1u8).saturating_add(0u8)
    }
    ///ch00
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 8
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch00(&self) -> bool {
        let raw_ch00 = self.data.view_bits::<Lsb0>()[8usize..9usize].load_le::<u8>();
        raw_ch00 == 1
    }
    ///ch01
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 9
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch01(&self) -> bool {
        let raw_ch01 = self.data.view_bits::<Lsb0>()[9usize..10usize].load_le::<u8>();
        raw_ch01 == 1
    }
    ///ch02
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 10
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch02(&self) -> bool {
        let raw_ch02 = self.data.view_bits::<Lsb0>()[10usize..11usize].load_le::<u8>();
        raw_ch02 == 1
    }
    ///ch03
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 11
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch03(&self) -> bool {
        let raw_ch03 = self.data.view_bits::<Lsb0>()[11usize..12usize].load_le::<u8>();
        raw_ch03 == 1
    }
    ///ch04
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 12
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch04(&self) -> bool {
        let raw_ch04 = self.data.view_bits::<Lsb0>()[12usize..13usize].load_le::<u8>();
        raw_ch04 == 1
    }
    ///ch05
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 13
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch05(&self) -> bool {
        let raw_ch05 = self.data.view_bits::<Lsb0>()[13usize..14usize].load_le::<u8>();
        raw_ch05 == 1
    }
    ///ch06
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 14
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch06(&self) -> bool {
        let raw_ch06 = self.data.view_bits::<Lsb0>()[14usize..15usize].load_le::<u8>();
        raw_ch06 == 1
    }
    ///ch07
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 15
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch07(&self) -> bool {
        let raw_ch07 = self.data.view_bits::<Lsb0>()[15usize..16usize].load_le::<u8>();
        raw_ch07 == 1
    }
    ///ch08
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 16
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch08(&self) -> bool {
        let raw_ch08 = self.data.view_bits::<Lsb0>()[16usize..17usize].load_le::<u8>();
        raw_ch08 == 1
    }
    ///ch09
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 17
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch09(&self) -> bool {
        let raw_ch09 = self.data.view_bits::<Lsb0>()[17usize..18usize].load_le::<u8>();
        raw_ch09 == 1
    }
    ///ch10
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 18
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch10(&self) -> bool {
        let raw_ch10 = self.data.view_bits::<Lsb0>()[18usize..19usize].load_le::<u8>();
        raw_ch10 == 1
    }
    ///ch11
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 19
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch11(&self) -> bool {
        let raw_ch11 = self.data.view_bits::<Lsb0>()[19usize..20usize].load_le::<u8>();
        raw_ch11 == 1
    }
    ///ch12
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 20
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch12(&self) -> bool {
        let raw_ch12 = self.data.view_bits::<Lsb0>()[20usize..21usize].load_le::<u8>();
        raw_ch12 == 1
    }
    ///ch13
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 21
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch13(&self) -> bool {
        let raw_ch13 = self.data.view_bits::<Lsb0>()[21usize..22usize].load_le::<u8>();
        raw_ch13 == 1
    }
    ///ch14
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 22
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch14(&self) -> bool {
        let raw_ch14 = self.data.view_bits::<Lsb0>()[22usize..23usize].load_le::<u8>();
        raw_ch14 == 1
    }
    ///ch15
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 23
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch15(&self) -> bool {
        let raw_ch15 = self.data.view_bits::<Lsb0>()[23usize..24usize].load_le::<u8>();
        raw_ch15 == 1
    }
    ///ch16
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 24
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch16(&self) -> bool {
        let raw_ch16 = self.data.view_bits::<Lsb0>()[24usize..25usize].load_le::<u8>();
        raw_ch16 == 1
    }
    ///ch17
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 25
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch17(&self) -> bool {
        let raw_ch17 = self.data.view_bits::<Lsb0>()[25usize..26usize].load_le::<u8>();
        raw_ch17 == 1
    }
    ///ch18
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 26
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch18(&self) -> bool {
        let raw_ch18 = self.data.view_bits::<Lsb0>()[26usize..27usize].load_le::<u8>();
        raw_ch18 == 1
    }
    ///ch19
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 27
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch19(&self) -> bool {
        let raw_ch19 = self.data.view_bits::<Lsb0>()[27usize..28usize].load_le::<u8>();
        raw_ch19 == 1
    }
    ///ch20
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 28
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch20(&self) -> bool {
        let raw_ch20 = self.data.view_bits::<Lsb0>()[28usize..29usize].load_le::<u8>();
        raw_ch20 == 1
    }
    ///ch21
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 29
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch21(&self) -> bool {
        let raw_ch21 = self.data.view_bits::<Lsb0>()[29usize..30usize].load_le::<u8>();
        raw_ch21 == 1
    }
    ///ch22
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 30
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch22(&self) -> bool {
        let raw_ch22 = self.data.view_bits::<Lsb0>()[30usize..31usize].load_le::<u8>();
        raw_ch22 == 1
    }
    ///ch23
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 31
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch23(&self) -> bool {
        let raw_ch23 = self.data.view_bits::<Lsb0>()[31usize..32usize].load_le::<u8>();
        raw_ch23 == 1
    }
    ///ch24
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 32
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch24(&self) -> bool {
        let raw_ch24 = self.data.view_bits::<Lsb0>()[32usize..33usize].load_le::<u8>();
        raw_ch24 == 1
    }
    ///ch25
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 33
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch25(&self) -> bool {
        let raw_ch25 = self.data.view_bits::<Lsb0>()[33usize..34usize].load_le::<u8>();
        raw_ch25 == 1
    }
    ///ch26
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 34
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch26(&self) -> bool {
        let raw_ch26 = self.data.view_bits::<Lsb0>()[34usize..35usize].load_le::<u8>();
        raw_ch26 == 1
    }
    ///ch27
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 35
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch27(&self) -> bool {
        let raw_ch27 = self.data.view_bits::<Lsb0>()[35usize..36usize].load_le::<u8>();
        raw_ch27 == 1
    }
    ///ch28
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 36
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch28(&self) -> bool {
        let raw_ch28 = self.data.view_bits::<Lsb0>()[36usize..37usize].load_le::<u8>();
        raw_ch28 == 1
    }
    ///ch29
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 37
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch29(&self) -> bool {
        let raw_ch29 = self.data.view_bits::<Lsb0>()[37usize..38usize].load_le::<u8>();
        raw_ch29 == 1
    }
    ///ch30
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 38
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch30(&self) -> bool {
        let raw_ch30 = self.data.view_bits::<Lsb0>()[38usize..39usize].load_le::<u8>();
        raw_ch30 == 1
    }
    ///ch31
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 39
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn ch31(&self) -> bool {
        let raw_ch31 = self.data.view_bits::<Lsb0>()[39usize..40usize].load_le::<u8>();
        raw_ch31 == 1
    }
    ///Set value of address
    ///- Min: 0
    ///- Max: 255
    ///
    ///Module address
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        let raw_value = value
            .checked_sub(0u8)
            .and_then(|v| v.checked_div(1u8))
            .ok_or(CanError::ValueOutOfRange)? as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[0usize..8usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch00
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch00(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[8usize..9usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch01
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch01(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[9usize..10usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch02
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch02(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[10usize..11usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch03
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch03(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[11usize..12usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch04
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch04(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[12usize..13usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch05
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch05(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[13usize..14usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch06
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch06(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[14usize..15usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch07
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch07(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[15usize..16usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch08
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch08(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[16usize..17usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch09
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch09(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[17usize..18usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch10
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch10(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[18usize..19usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch11
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch11(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[19usize..20usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch12
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch12(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[20usize..21usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch13
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch13(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[21usize..22usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch14
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch14(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[22usize..23usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch15
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch15(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[23usize..24usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch16
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch16(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[24usize..25usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch17
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch17(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[25usize..26usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch18
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch18(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[26usize..27usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch19
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch19(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[27usize..28usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch20
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch20(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[28usize..29usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch21
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch21(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[29usize..30usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch22
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch22(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[30usize..31usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch23
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch23(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[31usize..32usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch24
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch24(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[32usize..33usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch25
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch25(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[33usize..34usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch26
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch26(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[34usize..35usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch27
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch27(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[35usize..36usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch28
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch28(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[36usize..37usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch29
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch29(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[37usize..38usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch30
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch30(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[38usize..39usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch31
    ///- Min: 0
    ///- Max: 1
    pub fn set_ch31(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[39usize..40usize].store_le(storage_value);
        Ok(())
    }
}
impl GeneratedCanMessage<{ Self::LEN }> for DiStatusMsg {
    fn try_from_frame(frame: &impl Frame) -> Result<Self, CanError> {
        if frame.data().len() < Self::LEN {
            return Err(CanError::InvalidPayloadSize);
        }
        if frame.id() != Self::ID {
            return Err(CanError::InvalidFrameId);
        }
        let mut buf = [0u8; Self::LEN];
        buf.copy_from_slice(&frame.data()[..Self::LEN]);
        Ok(Self { data: buf })
    }
    fn encode(&self) -> [u8; Self::LEN] {
        self.data
    }
}
///LLP
///- ID: Standard 0 (0x0)
///- Size: 8 bytes
///- Transmitter: node
///
///12312312
#[derive(Debug, Clone)]
pub struct LlpMsg {
    data: [u8; 8usize],
}
impl LlpMsg {
    pub const ID: Id = Id::Standard(unsafe { StandardId::new_unchecked(0u16) });
    pub const LEN: usize = 8usize;
    pub fn new(address: u8) -> Result<Self, CanError> {
        let mut msg = Self { data: [0u8; Self::LEN] };
        msg.set_address(address)?;
        Ok(msg)
    }
    ///address
    ///- Min: 0
    ///- Max: 255
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 0
    ///- Size: 8 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    ///
    ///Module address
    pub fn address(&self) -> u8 {
        let raw_address = self.data.view_bits::<Lsb0>()[0usize..8usize].load_le::<u8>();
        (raw_address as u8).saturating_mul(1u8).saturating_add(0u8)
    }
    ///Set value of address
    ///- Min: 0
    ///- Max: 255
    ///
    ///Module address
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        let raw_value = value
            .checked_sub(0u8)
            .and_then(|v| v.checked_div(1u8))
            .ok_or(CanError::ValueOutOfRange)? as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[0usize..8usize].store_le(storage_value);
        Ok(())
    }
}
impl GeneratedCanMessage<{ Self::LEN }> for LlpMsg {
    fn try_from_frame(frame: &impl Frame) -> Result<Self, CanError> {
        if frame.data().len() < Self::LEN {
            return Err(CanError::InvalidPayloadSize);
        }
        if frame.id() != Self::ID {
            return Err(CanError::InvalidFrameId);
        }
        let mut buf = [0u8; Self::LEN];
        buf.copy_from_slice(&frame.data()[..Self::LEN]);
        Ok(Self { data: buf })
    }
    fn encode(&self) -> [u8; Self::LEN] {
        self.data
    }
}
///RQ_control
///- ID: Standard 32 (0x20)
///- Size: 2 bytes
///- Transmitter: VectorXXX
#[derive(Debug, Clone)]
pub struct RqControlMsg {
    data: [u8; 2usize],
}
impl RqControlMsg {
    pub const ID: Id = Id::Standard(unsafe { StandardId::new_unchecked(32u16) });
    pub const LEN: usize = 2usize;
    pub fn new(
        address: u8,
        ch0: bool,
        ch1: bool,
        ch2: bool,
        ch3: bool,
        ch4: bool,
        ch5: bool,
        ch6: bool,
        ch7: bool,
    ) -> Result<Self, CanError> {
        let mut msg = Self { data: [0u8; Self::LEN] };
        msg.set_address(address)?;
        msg.set_ch0(ch0)?;
        msg.set_ch1(ch1)?;
        msg.set_ch2(ch2)?;
        msg.set_ch3(ch3)?;
        msg.set_ch4(ch4)?;
        msg.set_ch5(ch5)?;
        msg.set_ch6(ch6)?;
        msg.set_ch7(ch7)?;
        Ok(msg)
    }
    ///address
    ///- Min: 0
    ///- Max: 255
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 0
    ///- Size: 8 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    pub fn address(&self) -> u8 {
        let raw_address = self.data.view_bits::<Lsb0>()[0usize..8usize].load_le::<u8>();
        (raw_address as u8).saturating_mul(1u8).saturating_add(0u8)
    }
    ///ch0
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 8
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    ///
    ///Set CH0 state
    pub fn ch0(&self) -> bool {
        let raw_ch0 = self.data.view_bits::<Lsb0>()[8usize..9usize].load_le::<u8>();
        raw_ch0 == 1
    }
    ///ch1
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 9
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    ///
    ///Set CH1 state
    pub fn ch1(&self) -> bool {
        let raw_ch1 = self.data.view_bits::<Lsb0>()[9usize..10usize].load_le::<u8>();
        raw_ch1 == 1
    }
    ///ch2
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 10
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    ///
    ///Set CH2 state
    pub fn ch2(&self) -> bool {
        let raw_ch2 = self.data.view_bits::<Lsb0>()[10usize..11usize].load_le::<u8>();
        raw_ch2 == 1
    }
    ///ch3
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 11
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    ///
    ///Set CH3 state
    pub fn ch3(&self) -> bool {
        let raw_ch3 = self.data.view_bits::<Lsb0>()[11usize..12usize].load_le::<u8>();
        raw_ch3 == 1
    }
    ///ch4
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 12
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    ///
    ///Set CH4 state
    pub fn ch4(&self) -> bool {
        let raw_ch4 = self.data.view_bits::<Lsb0>()[12usize..13usize].load_le::<u8>();
        raw_ch4 == 1
    }
    ///ch5
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 13
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    ///
    ///Set CH5 state
    pub fn ch5(&self) -> bool {
        let raw_ch5 = self.data.view_bits::<Lsb0>()[13usize..14usize].load_le::<u8>();
        raw_ch5 == 1
    }
    ///ch6
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 14
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    ///
    ///Set CH6 state
    pub fn ch6(&self) -> bool {
        let raw_ch6 = self.data.view_bits::<Lsb0>()[14usize..15usize].load_le::<u8>();
        raw_ch6 == 1
    }
    ///ch7
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 15
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: LittleEndian
    ///- Type: unsigned
    ///
    ///Set CH7 state
    pub fn ch7(&self) -> bool {
        let raw_ch7 = self.data.view_bits::<Lsb0>()[15usize..16usize].load_le::<u8>();
        raw_ch7 == 1
    }
    ///Set value of address
    ///- Min: 0
    ///- Max: 255
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        let raw_value = value
            .checked_sub(0u8)
            .and_then(|v| v.checked_div(1u8))
            .ok_or(CanError::ValueOutOfRange)? as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[0usize..8usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch0
    ///- Min: 0
    ///- Max: 1
    ///
    ///Set CH0 state
    pub fn set_ch0(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[8usize..9usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch1
    ///- Min: 0
    ///- Max: 1
    ///
    ///Set CH1 state
    pub fn set_ch1(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[9usize..10usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch2
    ///- Min: 0
    ///- Max: 1
    ///
    ///Set CH2 state
    pub fn set_ch2(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[10usize..11usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch3
    ///- Min: 0
    ///- Max: 1
    ///
    ///Set CH3 state
    pub fn set_ch3(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[11usize..12usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch4
    ///- Min: 0
    ///- Max: 1
    ///
    ///Set CH4 state
    pub fn set_ch4(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[12usize..13usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch5
    ///- Min: 0
    ///- Max: 1
    ///
    ///Set CH5 state
    pub fn set_ch5(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[13usize..14usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch6
    ///- Min: 0
    ///- Max: 1
    ///
    ///Set CH6 state
    pub fn set_ch6(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[14usize..15usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch7
    ///- Min: 0
    ///- Max: 1
    ///
    ///Set CH7 state
    pub fn set_ch7(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[15usize..16usize].store_le(storage_value);
        Ok(())
    }
}
impl GeneratedCanMessage<{ Self::LEN }> for RqControlMsg {
    fn try_from_frame(frame: &impl Frame) -> Result<Self, CanError> {
        if frame.data().len() < Self::LEN {
            return Err(CanError::InvalidPayloadSize);
        }
        if frame.id() != Self::ID {
            return Err(CanError::InvalidFrameId);
        }
        let mut buf = [0u8; Self::LEN];
        buf.copy_from_slice(&frame.data()[..Self::LEN]);
        Ok(Self { data: buf })
    }
    fn encode(&self) -> [u8; Self::LEN] {
        self.data
    }
}
#[cfg(test)]
mod generated_tests {
    use super::*;
    use arbitrary::Unstructured;
    const SEEDS: &[&[u8]] = &[
        &[0u8; 128],
        &[1u8; 128],
        &[2u8; 128],
        &[3u8; 128],
        &[5u8; 128],
        &[8u8; 128],
        &[13u8; 128],
        &[21u8; 128],
        &[34u8; 128],
        &[55u8; 128],
        &[89u8; 128],
        &[134u8; 128],
        &[223u8; 128],
        &[255u8; 128],
    ];
    #[test]
    fn test_ait_status_msg() {
        for seed in SEEDS {
            let mut u = Unstructured::new(seed);
            let mut msg = AitStatusMsg::new()
                .expect("constructor should accept generated test values");
        }
    }
    #[test]
    fn test_ait_meas_msg() {
        for seed in SEEDS {
            let mut u = Unstructured::new(seed);
            let address_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=255u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let ch0_offset_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=15u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let ch0_tc_type_value = {
                const VARIANTS: &[AitMeasch0TcTypeEnum] = &[
                    AitMeasch0TcTypeEnum::K,
                    AitMeasch0TcTypeEnum::J,
                    AitMeasch0TcTypeEnum::N,
                    AitMeasch0TcTypeEnum::R,
                    AitMeasch0TcTypeEnum::S,
                    AitMeasch0TcTypeEnum::B,
                    AitMeasch0TcTypeEnum::T,
                    AitMeasch0TcTypeEnum::E,
                ];
                let idx = u
                    .int_in_range(0usize..=7usize)
                    .expect("failed to generate enum variant index");
                VARIANTS[idx]
            };
            let ch0_value_value: f32 = {
                let mut x: f32 = u
                    .arbitrary()
                    .expect("failed to generate physical float value");
                x = x.min(2000f32);
                x.max(-300f32)
            };
            let ch0_status_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=15u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let ch1_tc_type_value = {
                const VARIANTS: &[AitMeasch1TcTypeEnum] = &[
                    AitMeasch1TcTypeEnum::K,
                    AitMeasch1TcTypeEnum::J,
                    AitMeasch1TcTypeEnum::N,
                    AitMeasch1TcTypeEnum::R,
                    AitMeasch1TcTypeEnum::S,
                    AitMeasch1TcTypeEnum::B,
                    AitMeasch1TcTypeEnum::T,
                    AitMeasch1TcTypeEnum::E,
                ];
                let idx = u
                    .int_in_range(0usize..=7usize)
                    .expect("failed to generate enum variant index");
                VARIANTS[idx]
            };
            let ch1_value_value: f32 = {
                let mut x: f32 = u
                    .arbitrary()
                    .expect("failed to generate physical float value");
                x = x.min(2000f32);
                x.max(-300f32)
            };
            let ch1_status_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=15u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let mut msg = AitMeasMsg::new(
                    address_value,
                    ch0_offset_value,
                    ch0_tc_type_value,
                    ch0_value_value,
                    ch0_status_value,
                    ch1_tc_type_value,
                    ch1_value_value,
                    ch1_status_value,
                )
                .expect("constructor should accept generated test values");
            assert_eq!(
                msg.address(), address_value, "getter `{}` returned unexpected value",
                stringify!(address),
            );
            assert_eq!(
                msg.ch0_offset(), ch0_offset_value,
                "getter `{}` returned unexpected value", stringify!(ch0_offset),
            );
            assert_eq!(
                msg.ch0_tc_type()
                .expect("enum getter should decode generated enum value"),
                ch0_tc_type_value
            );
            let actual = msg.ch0_value();
            let expected = ch0_value_value;
            let tolerance = (expected.abs() * 0.0001).max(0.0001);
            assert!(
                (actual - expected).abs() <= tolerance,
                "getter `{}` returned {:?}, expected {:?}", stringify!(ch0_value),
                actual, expected,
            );
            assert_eq!(
                msg.ch0_status(), ch0_status_value,
                "getter `{}` returned unexpected value", stringify!(ch0_status),
            );
            assert_eq!(
                msg.ch1_tc_type()
                .expect("enum getter should decode generated enum value"),
                ch1_tc_type_value
            );
            let actual = msg.ch1_value();
            let expected = ch1_value_value;
            let tolerance = (expected.abs() * 0.0001).max(0.0001);
            assert!(
                (actual - expected).abs() <= tolerance,
                "getter `{}` returned {:?}, expected {:?}", stringify!(ch1_value),
                actual, expected,
            );
            assert_eq!(
                msg.ch1_status(), ch1_status_value,
                "getter `{}` returned unexpected value", stringify!(ch1_status),
            );
            let address_next_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=255u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let ch0_offset_next_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=15u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let ch0_tc_type_next_value = {
                const VARIANTS: &[AitMeasch0TcTypeEnum] = &[
                    AitMeasch0TcTypeEnum::K,
                    AitMeasch0TcTypeEnum::J,
                    AitMeasch0TcTypeEnum::N,
                    AitMeasch0TcTypeEnum::R,
                    AitMeasch0TcTypeEnum::S,
                    AitMeasch0TcTypeEnum::B,
                    AitMeasch0TcTypeEnum::T,
                    AitMeasch0TcTypeEnum::E,
                ];
                let idx = u
                    .int_in_range(0usize..=7usize)
                    .expect("failed to generate enum variant index");
                VARIANTS[idx]
            };
            let ch0_value_next_value: f32 = {
                let mut x: f32 = u
                    .arbitrary()
                    .expect("failed to generate physical float value");
                x = x.min(2000f32);
                x.max(-300f32)
            };
            let ch0_status_next_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=15u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let ch1_tc_type_next_value = {
                const VARIANTS: &[AitMeasch1TcTypeEnum] = &[
                    AitMeasch1TcTypeEnum::K,
                    AitMeasch1TcTypeEnum::J,
                    AitMeasch1TcTypeEnum::N,
                    AitMeasch1TcTypeEnum::R,
                    AitMeasch1TcTypeEnum::S,
                    AitMeasch1TcTypeEnum::B,
                    AitMeasch1TcTypeEnum::T,
                    AitMeasch1TcTypeEnum::E,
                ];
                let idx = u
                    .int_in_range(0usize..=7usize)
                    .expect("failed to generate enum variant index");
                VARIANTS[idx]
            };
            let ch1_value_next_value: f32 = {
                let mut x: f32 = u
                    .arbitrary()
                    .expect("failed to generate physical float value");
                x = x.min(2000f32);
                x.max(-300f32)
            };
            let ch1_status_next_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=15u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            msg.set_address(address_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch0_offset(ch0_offset_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch0_tc_type(ch0_tc_type_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch0_value(ch0_value_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch0_status(ch0_status_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch1_tc_type(ch1_tc_type_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch1_value(ch1_value_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch1_status(ch1_status_next_value)
                .expect("setter should accept generated test value");
            assert_eq!(
                msg.address(), address_next_value,
                "getter `{}` returned unexpected value", stringify!(address),
            );
            assert_eq!(
                msg.ch0_offset(), ch0_offset_next_value,
                "getter `{}` returned unexpected value", stringify!(ch0_offset),
            );
            assert_eq!(
                msg.ch0_tc_type()
                .expect("enum getter should decode generated enum value"),
                ch0_tc_type_next_value
            );
            let actual = msg.ch0_value();
            let expected = ch0_value_next_value;
            let tolerance = (expected.abs() * 0.0001).max(0.0001);
            assert!(
                (actual - expected).abs() <= tolerance,
                "getter `{}` returned {:?}, expected {:?}", stringify!(ch0_value),
                actual, expected,
            );
            assert_eq!(
                msg.ch0_status(), ch0_status_next_value,
                "getter `{}` returned unexpected value", stringify!(ch0_status),
            );
            assert_eq!(
                msg.ch1_tc_type()
                .expect("enum getter should decode generated enum value"),
                ch1_tc_type_next_value
            );
            let actual = msg.ch1_value();
            let expected = ch1_value_next_value;
            let tolerance = (expected.abs() * 0.0001).max(0.0001);
            assert!(
                (actual - expected).abs() <= tolerance,
                "getter `{}` returned {:?}, expected {:?}", stringify!(ch1_value),
                actual, expected,
            );
            assert_eq!(
                msg.ch1_status(), ch1_status_next_value,
                "getter `{}` returned unexpected value", stringify!(ch1_status),
            );
        }
    }
    #[test]
    fn test_aiv_status_msg() {
        for seed in SEEDS {
            let mut u = Unstructured::new(seed);
            let address_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=255u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let channel_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=15u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let value_value: i32 = {
                let raw = u
                    .int_in_range(0i32..=0i32)
                    .expect("failed to generate physical interger value");
                raw
            };
            let mut msg = AivStatusMsg::new(address_value, channel_value, value_value)
                .expect("constructor should accept generated test values");
            assert_eq!(
                msg.address(), address_value, "getter `{}` returned unexpected value",
                stringify!(address),
            );
            assert_eq!(
                msg.channel(), channel_value, "getter `{}` returned unexpected value",
                stringify!(channel),
            );
            assert_eq!(
                msg.value(), value_value, "getter `{}` returned unexpected value",
                stringify!(value),
            );
            let address_next_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=255u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let channel_next_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=15u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let value_next_value: i32 = {
                let raw = u
                    .int_in_range(0i32..=0i32)
                    .expect("failed to generate physical interger value");
                raw
            };
            msg.set_address(address_next_value)
                .expect("setter should accept generated test value");
            msg.set_channel(channel_next_value)
                .expect("setter should accept generated test value");
            msg.set_value(value_next_value)
                .expect("setter should accept generated test value");
            assert_eq!(
                msg.address(), address_next_value,
                "getter `{}` returned unexpected value", stringify!(address),
            );
            assert_eq!(
                msg.channel(), channel_next_value,
                "getter `{}` returned unexpected value", stringify!(channel),
            );
            assert_eq!(
                msg.value(), value_next_value, "getter `{}` returned unexpected value",
                stringify!(value),
            );
        }
    }
    #[test]
    fn test_aiw_msg() {
        for seed in SEEDS {
            let mut u = Unstructured::new(seed);
            let address_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=255u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let channel_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=15u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let value_value: u32 = {
                let raw = u
                    .int_in_range(0u32..=0u32)
                    .expect("failed to generate physical interger value");
                raw
            };
            let mut msg = AiwMsg::new(address_value, channel_value, value_value)
                .expect("constructor should accept generated test values");
            assert_eq!(
                msg.address(), address_value, "getter `{}` returned unexpected value",
                stringify!(address),
            );
            assert_eq!(
                msg.channel(), channel_value, "getter `{}` returned unexpected value",
                stringify!(channel),
            );
            assert_eq!(
                msg.value(), value_value, "getter `{}` returned unexpected value",
                stringify!(value),
            );
            let address_next_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=255u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let channel_next_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=15u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let value_next_value: u32 = {
                let raw = u
                    .int_in_range(0u32..=0u32)
                    .expect("failed to generate physical interger value");
                raw
            };
            msg.set_address(address_next_value)
                .expect("setter should accept generated test value");
            msg.set_channel(channel_next_value)
                .expect("setter should accept generated test value");
            msg.set_value(value_next_value)
                .expect("setter should accept generated test value");
            assert_eq!(
                msg.address(), address_next_value,
                "getter `{}` returned unexpected value", stringify!(address),
            );
            assert_eq!(
                msg.channel(), channel_next_value,
                "getter `{}` returned unexpected value", stringify!(channel),
            );
            assert_eq!(
                msg.value(), value_next_value, "getter `{}` returned unexpected value",
                stringify!(value),
            );
        }
    }
    #[test]
    fn test_di_status_msg() {
        for seed in SEEDS {
            let mut u = Unstructured::new(seed);
            let address_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=255u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let ch00_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch01_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch02_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch03_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch04_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch05_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch06_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch07_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch08_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch09_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch10_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch11_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch12_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch13_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch14_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch15_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch16_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch17_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch18_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch19_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch20_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch21_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch22_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch23_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch24_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch25_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch26_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch27_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch28_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch29_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch30_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch31_value: bool = u.arbitrary().expect("failed to generate bool");
            let mut msg = DiStatusMsg::new(
                    address_value,
                    ch00_value,
                    ch01_value,
                    ch02_value,
                    ch03_value,
                    ch04_value,
                    ch05_value,
                    ch06_value,
                    ch07_value,
                    ch08_value,
                    ch09_value,
                    ch10_value,
                    ch11_value,
                    ch12_value,
                    ch13_value,
                    ch14_value,
                    ch15_value,
                    ch16_value,
                    ch17_value,
                    ch18_value,
                    ch19_value,
                    ch20_value,
                    ch21_value,
                    ch22_value,
                    ch23_value,
                    ch24_value,
                    ch25_value,
                    ch26_value,
                    ch27_value,
                    ch28_value,
                    ch29_value,
                    ch30_value,
                    ch31_value,
                )
                .expect("constructor should accept generated test values");
            assert_eq!(
                msg.address(), address_value, "getter `{}` returned unexpected value",
                stringify!(address),
            );
            assert_eq!(
                msg.ch00(), ch00_value, "getter `{}` returned unexpected value",
                stringify!(ch00),
            );
            assert_eq!(
                msg.ch01(), ch01_value, "getter `{}` returned unexpected value",
                stringify!(ch01),
            );
            assert_eq!(
                msg.ch02(), ch02_value, "getter `{}` returned unexpected value",
                stringify!(ch02),
            );
            assert_eq!(
                msg.ch03(), ch03_value, "getter `{}` returned unexpected value",
                stringify!(ch03),
            );
            assert_eq!(
                msg.ch04(), ch04_value, "getter `{}` returned unexpected value",
                stringify!(ch04),
            );
            assert_eq!(
                msg.ch05(), ch05_value, "getter `{}` returned unexpected value",
                stringify!(ch05),
            );
            assert_eq!(
                msg.ch06(), ch06_value, "getter `{}` returned unexpected value",
                stringify!(ch06),
            );
            assert_eq!(
                msg.ch07(), ch07_value, "getter `{}` returned unexpected value",
                stringify!(ch07),
            );
            assert_eq!(
                msg.ch08(), ch08_value, "getter `{}` returned unexpected value",
                stringify!(ch08),
            );
            assert_eq!(
                msg.ch09(), ch09_value, "getter `{}` returned unexpected value",
                stringify!(ch09),
            );
            assert_eq!(
                msg.ch10(), ch10_value, "getter `{}` returned unexpected value",
                stringify!(ch10),
            );
            assert_eq!(
                msg.ch11(), ch11_value, "getter `{}` returned unexpected value",
                stringify!(ch11),
            );
            assert_eq!(
                msg.ch12(), ch12_value, "getter `{}` returned unexpected value",
                stringify!(ch12),
            );
            assert_eq!(
                msg.ch13(), ch13_value, "getter `{}` returned unexpected value",
                stringify!(ch13),
            );
            assert_eq!(
                msg.ch14(), ch14_value, "getter `{}` returned unexpected value",
                stringify!(ch14),
            );
            assert_eq!(
                msg.ch15(), ch15_value, "getter `{}` returned unexpected value",
                stringify!(ch15),
            );
            assert_eq!(
                msg.ch16(), ch16_value, "getter `{}` returned unexpected value",
                stringify!(ch16),
            );
            assert_eq!(
                msg.ch17(), ch17_value, "getter `{}` returned unexpected value",
                stringify!(ch17),
            );
            assert_eq!(
                msg.ch18(), ch18_value, "getter `{}` returned unexpected value",
                stringify!(ch18),
            );
            assert_eq!(
                msg.ch19(), ch19_value, "getter `{}` returned unexpected value",
                stringify!(ch19),
            );
            assert_eq!(
                msg.ch20(), ch20_value, "getter `{}` returned unexpected value",
                stringify!(ch20),
            );
            assert_eq!(
                msg.ch21(), ch21_value, "getter `{}` returned unexpected value",
                stringify!(ch21),
            );
            assert_eq!(
                msg.ch22(), ch22_value, "getter `{}` returned unexpected value",
                stringify!(ch22),
            );
            assert_eq!(
                msg.ch23(), ch23_value, "getter `{}` returned unexpected value",
                stringify!(ch23),
            );
            assert_eq!(
                msg.ch24(), ch24_value, "getter `{}` returned unexpected value",
                stringify!(ch24),
            );
            assert_eq!(
                msg.ch25(), ch25_value, "getter `{}` returned unexpected value",
                stringify!(ch25),
            );
            assert_eq!(
                msg.ch26(), ch26_value, "getter `{}` returned unexpected value",
                stringify!(ch26),
            );
            assert_eq!(
                msg.ch27(), ch27_value, "getter `{}` returned unexpected value",
                stringify!(ch27),
            );
            assert_eq!(
                msg.ch28(), ch28_value, "getter `{}` returned unexpected value",
                stringify!(ch28),
            );
            assert_eq!(
                msg.ch29(), ch29_value, "getter `{}` returned unexpected value",
                stringify!(ch29),
            );
            assert_eq!(
                msg.ch30(), ch30_value, "getter `{}` returned unexpected value",
                stringify!(ch30),
            );
            assert_eq!(
                msg.ch31(), ch31_value, "getter `{}` returned unexpected value",
                stringify!(ch31),
            );
            let address_next_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=255u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let ch00_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch01_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch02_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch03_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch04_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch05_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch06_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch07_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch08_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch09_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch10_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch11_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch12_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch13_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch14_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch15_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch16_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch17_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch18_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch19_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch20_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch21_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch22_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch23_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch24_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch25_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch26_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch27_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch28_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch29_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch30_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch31_next_value: bool = u.arbitrary().expect("failed to generate bool");
            msg.set_address(address_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch00(ch00_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch01(ch01_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch02(ch02_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch03(ch03_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch04(ch04_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch05(ch05_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch06(ch06_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch07(ch07_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch08(ch08_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch09(ch09_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch10(ch10_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch11(ch11_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch12(ch12_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch13(ch13_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch14(ch14_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch15(ch15_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch16(ch16_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch17(ch17_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch18(ch18_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch19(ch19_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch20(ch20_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch21(ch21_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch22(ch22_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch23(ch23_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch24(ch24_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch25(ch25_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch26(ch26_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch27(ch27_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch28(ch28_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch29(ch29_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch30(ch30_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch31(ch31_next_value)
                .expect("setter should accept generated test value");
            assert_eq!(
                msg.address(), address_next_value,
                "getter `{}` returned unexpected value", stringify!(address),
            );
            assert_eq!(
                msg.ch00(), ch00_next_value, "getter `{}` returned unexpected value",
                stringify!(ch00),
            );
            assert_eq!(
                msg.ch01(), ch01_next_value, "getter `{}` returned unexpected value",
                stringify!(ch01),
            );
            assert_eq!(
                msg.ch02(), ch02_next_value, "getter `{}` returned unexpected value",
                stringify!(ch02),
            );
            assert_eq!(
                msg.ch03(), ch03_next_value, "getter `{}` returned unexpected value",
                stringify!(ch03),
            );
            assert_eq!(
                msg.ch04(), ch04_next_value, "getter `{}` returned unexpected value",
                stringify!(ch04),
            );
            assert_eq!(
                msg.ch05(), ch05_next_value, "getter `{}` returned unexpected value",
                stringify!(ch05),
            );
            assert_eq!(
                msg.ch06(), ch06_next_value, "getter `{}` returned unexpected value",
                stringify!(ch06),
            );
            assert_eq!(
                msg.ch07(), ch07_next_value, "getter `{}` returned unexpected value",
                stringify!(ch07),
            );
            assert_eq!(
                msg.ch08(), ch08_next_value, "getter `{}` returned unexpected value",
                stringify!(ch08),
            );
            assert_eq!(
                msg.ch09(), ch09_next_value, "getter `{}` returned unexpected value",
                stringify!(ch09),
            );
            assert_eq!(
                msg.ch10(), ch10_next_value, "getter `{}` returned unexpected value",
                stringify!(ch10),
            );
            assert_eq!(
                msg.ch11(), ch11_next_value, "getter `{}` returned unexpected value",
                stringify!(ch11),
            );
            assert_eq!(
                msg.ch12(), ch12_next_value, "getter `{}` returned unexpected value",
                stringify!(ch12),
            );
            assert_eq!(
                msg.ch13(), ch13_next_value, "getter `{}` returned unexpected value",
                stringify!(ch13),
            );
            assert_eq!(
                msg.ch14(), ch14_next_value, "getter `{}` returned unexpected value",
                stringify!(ch14),
            );
            assert_eq!(
                msg.ch15(), ch15_next_value, "getter `{}` returned unexpected value",
                stringify!(ch15),
            );
            assert_eq!(
                msg.ch16(), ch16_next_value, "getter `{}` returned unexpected value",
                stringify!(ch16),
            );
            assert_eq!(
                msg.ch17(), ch17_next_value, "getter `{}` returned unexpected value",
                stringify!(ch17),
            );
            assert_eq!(
                msg.ch18(), ch18_next_value, "getter `{}` returned unexpected value",
                stringify!(ch18),
            );
            assert_eq!(
                msg.ch19(), ch19_next_value, "getter `{}` returned unexpected value",
                stringify!(ch19),
            );
            assert_eq!(
                msg.ch20(), ch20_next_value, "getter `{}` returned unexpected value",
                stringify!(ch20),
            );
            assert_eq!(
                msg.ch21(), ch21_next_value, "getter `{}` returned unexpected value",
                stringify!(ch21),
            );
            assert_eq!(
                msg.ch22(), ch22_next_value, "getter `{}` returned unexpected value",
                stringify!(ch22),
            );
            assert_eq!(
                msg.ch23(), ch23_next_value, "getter `{}` returned unexpected value",
                stringify!(ch23),
            );
            assert_eq!(
                msg.ch24(), ch24_next_value, "getter `{}` returned unexpected value",
                stringify!(ch24),
            );
            assert_eq!(
                msg.ch25(), ch25_next_value, "getter `{}` returned unexpected value",
                stringify!(ch25),
            );
            assert_eq!(
                msg.ch26(), ch26_next_value, "getter `{}` returned unexpected value",
                stringify!(ch26),
            );
            assert_eq!(
                msg.ch27(), ch27_next_value, "getter `{}` returned unexpected value",
                stringify!(ch27),
            );
            assert_eq!(
                msg.ch28(), ch28_next_value, "getter `{}` returned unexpected value",
                stringify!(ch28),
            );
            assert_eq!(
                msg.ch29(), ch29_next_value, "getter `{}` returned unexpected value",
                stringify!(ch29),
            );
            assert_eq!(
                msg.ch30(), ch30_next_value, "getter `{}` returned unexpected value",
                stringify!(ch30),
            );
            assert_eq!(
                msg.ch31(), ch31_next_value, "getter `{}` returned unexpected value",
                stringify!(ch31),
            );
        }
    }
    #[test]
    fn test_llp_msg() {
        for seed in SEEDS {
            let mut u = Unstructured::new(seed);
            let address_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=255u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let mut msg = LlpMsg::new(address_value)
                .expect("constructor should accept generated test values");
            assert_eq!(
                msg.address(), address_value, "getter `{}` returned unexpected value",
                stringify!(address),
            );
            let address_next_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=255u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            msg.set_address(address_next_value)
                .expect("setter should accept generated test value");
            assert_eq!(
                msg.address(), address_next_value,
                "getter `{}` returned unexpected value", stringify!(address),
            );
        }
    }
    #[test]
    fn test_rq_control_msg() {
        for seed in SEEDS {
            let mut u = Unstructured::new(seed);
            let address_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=255u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let ch0_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch1_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch2_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch3_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch4_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch5_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch6_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch7_value: bool = u.arbitrary().expect("failed to generate bool");
            let mut msg = RqControlMsg::new(
                    address_value,
                    ch0_value,
                    ch1_value,
                    ch2_value,
                    ch3_value,
                    ch4_value,
                    ch5_value,
                    ch6_value,
                    ch7_value,
                )
                .expect("constructor should accept generated test values");
            assert_eq!(
                msg.address(), address_value, "getter `{}` returned unexpected value",
                stringify!(address),
            );
            assert_eq!(
                msg.ch0(), ch0_value, "getter `{}` returned unexpected value",
                stringify!(ch0),
            );
            assert_eq!(
                msg.ch1(), ch1_value, "getter `{}` returned unexpected value",
                stringify!(ch1),
            );
            assert_eq!(
                msg.ch2(), ch2_value, "getter `{}` returned unexpected value",
                stringify!(ch2),
            );
            assert_eq!(
                msg.ch3(), ch3_value, "getter `{}` returned unexpected value",
                stringify!(ch3),
            );
            assert_eq!(
                msg.ch4(), ch4_value, "getter `{}` returned unexpected value",
                stringify!(ch4),
            );
            assert_eq!(
                msg.ch5(), ch5_value, "getter `{}` returned unexpected value",
                stringify!(ch5),
            );
            assert_eq!(
                msg.ch6(), ch6_value, "getter `{}` returned unexpected value",
                stringify!(ch6),
            );
            assert_eq!(
                msg.ch7(), ch7_value, "getter `{}` returned unexpected value",
                stringify!(ch7),
            );
            let address_next_value: u8 = {
                let raw = u
                    .int_in_range(0u8..=255u8)
                    .expect("failed to generate physical interger value");
                raw
            };
            let ch0_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch1_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch2_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch3_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch4_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch5_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch6_next_value: bool = u.arbitrary().expect("failed to generate bool");
            let ch7_next_value: bool = u.arbitrary().expect("failed to generate bool");
            msg.set_address(address_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch0(ch0_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch1(ch1_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch2(ch2_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch3(ch3_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch4(ch4_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch5(ch5_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch6(ch6_next_value)
                .expect("setter should accept generated test value");
            msg.set_ch7(ch7_next_value)
                .expect("setter should accept generated test value");
            assert_eq!(
                msg.address(), address_next_value,
                "getter `{}` returned unexpected value", stringify!(address),
            );
            assert_eq!(
                msg.ch0(), ch0_next_value, "getter `{}` returned unexpected value",
                stringify!(ch0),
            );
            assert_eq!(
                msg.ch1(), ch1_next_value, "getter `{}` returned unexpected value",
                stringify!(ch1),
            );
            assert_eq!(
                msg.ch2(), ch2_next_value, "getter `{}` returned unexpected value",
                stringify!(ch2),
            );
            assert_eq!(
                msg.ch3(), ch3_next_value, "getter `{}` returned unexpected value",
                stringify!(ch3),
            );
            assert_eq!(
                msg.ch4(), ch4_next_value, "getter `{}` returned unexpected value",
                stringify!(ch4),
            );
            assert_eq!(
                msg.ch5(), ch5_next_value, "getter `{}` returned unexpected value",
                stringify!(ch5),
            );
            assert_eq!(
                msg.ch6(), ch6_next_value, "getter `{}` returned unexpected value",
                stringify!(ch6),
            );
            assert_eq!(
                msg.ch7(), ch7_next_value, "getter `{}` returned unexpected value",
                stringify!(ch7),
            );
        }
    }
}
