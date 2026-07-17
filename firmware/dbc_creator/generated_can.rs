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
pub trait GeneratedCanMessage<const LEN: usize>: Sized {
    fn try_from_frame(frame: &impl Frame) -> Result<Self, CanError>;
    fn encode(&self) -> [u8; LEN];
}
#[derive(Debug, Clone)]
pub enum Msg {
    PmioDIx32(PmioDIx32Msg),
    Pmcpllp(PmcpllpMsg),
}
impl Msg {
    fn try_from(frame: &impl Frame) -> Result<Self, CanError> {
        let result = match frame.id() {
            PmioDIx32Msg::ID => Msg::PmioDIx32(PmioDIx32Msg::try_from_frame(frame)?),
            PmcpllpMsg::ID => Msg::Pmcpllp(PmcpllpMsg::try_from_frame(frame)?),
            _ => return Err(CanError::UnknownFrameId),
        };
        Ok(result)
    }
}
///PMIO_DIx32
///- ID: Standard 119 (0x77)
///- Size: 8 bytes
///- Transmitter: node
#[derive(Debug, Clone)]
pub struct PmioDIx32Msg {
    data: [u8; 8usize],
}
impl PmioDIx32Msg {
    pub const ID: Id = Id::Standard(unsafe { StandardId::new_unchecked(119u16) });
    pub const LEN: usize = 8usize;
    pub fn new(module_address: u8, ch00: bool, ch01: bool) -> Result<Self, CanError> {
        let mut msg = Self { data: [0u8; Self::LEN] };
        msg.set_module_address(module_address)?;
        msg.set_ch00(ch00)?;
        msg.set_ch01(ch01)?;
        Ok(msg)
    }
    ///module_address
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
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        let raw_module_address = self
            .data
            .view_bits::<Lsb0>()[0usize..8usize]
            .load_le::<u8>();
        (raw_module_address as u8).saturating_mul(1u8).saturating_add(0u8)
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
    #[inline(always)]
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
    #[inline(always)]
    pub fn ch01(&self) -> bool {
        let raw_ch01 = self.data.view_bits::<Lsb0>()[9usize..10usize].load_le::<u8>();
        raw_ch01 == 1
    }
    ///Set value of module_address
    ///- Min: 0
    ///- Max: 255
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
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
    #[inline(always)]
    pub fn set_ch00(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[8usize..9usize].store_le(storage_value);
        Ok(())
    }
    ///Set value of ch01
    ///- Min: 0
    ///- Max: 1
    #[inline(always)]
    pub fn set_ch01(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Lsb0>()[9usize..10usize].store_le(storage_value);
        Ok(())
    }
}
impl GeneratedCanMessage<{ Self::LEN }> for PmioDIx32Msg {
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
///PMCPLLP
///- ID: Standard 120 (0x78)
///- Size: 4 bytes
///- Transmitter: node
#[derive(Debug, Clone)]
pub struct PmcpllpMsg {
    data: [u8; 4usize],
}
impl PmcpllpMsg {
    pub const ID: Id = Id::Standard(unsafe { StandardId::new_unchecked(120u16) });
    pub const LEN: usize = 4usize;
    pub fn new(watchdog: bool) -> Result<Self, CanError> {
        let mut msg = Self { data: [0u8; Self::LEN] };
        msg.set_watchdog(watchdog)?;
        Ok(msg)
    }
    ///Watchdog
    ///- Min: 0
    ///- Max: 1
    ///- Unit:
    ///- Receivers: VectorXXX
    ///- Start bit: 7
    ///- Size: 1 bits
    ///- Factor: 1
    ///- Offset: 0
    ///- Byte order: BigEndian
    ///- Type: unsigned
    #[inline(always)]
    pub fn watchdog(&self) -> bool {
        let raw_watchdog = self.data.view_bits::<Msb0>()[7usize..8usize].load_be::<u8>();
        raw_watchdog == 1
    }
    ///Set value of Watchdog
    ///- Min: 0
    ///- Max: 1
    #[inline(always)]
    pub fn set_watchdog(&mut self, value: bool) -> Result<(), CanError> {
        let raw_value = value as u8;
        let storage_value = raw_value as u8;
        self.data.view_bits_mut::<Msb0>()[7usize..8usize].store_be(storage_value);
        Ok(())
    }
}
impl GeneratedCanMessage<{ Self::LEN }> for PmcpllpMsg {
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
