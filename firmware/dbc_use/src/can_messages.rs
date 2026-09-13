/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "../ek_modules.dbc,../add_file.dbc";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "";
#[allow(unused_imports)]
use core::ops::BitOr;
#[allow(unused_imports)]
use bitvec::prelude::*;
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
#[derive(Clone)]
#[derive(Debug)]
pub enum Messages {
    /// AIT_status
    AitStatus(AitStatus),
    /// AIT_meas
    AitMeas(AitMeas),
    /// AIV_status
    AivStatus(AivStatus),
    /// AIW
    Aiw(Aiw),
    /// DI_status
    DiStatus(DiStatus),
    /// LLP
    Llp(Llp),
    /// RQ_control
    RqControl(RqControl),
    /// test_add_file
    TestAddFile(TestAddFile),
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            AitStatus::MESSAGE_ID => Messages::AitStatus(AitStatus::try_from(payload)?),
            AitMeas::MESSAGE_ID => Messages::AitMeas(AitMeas::try_from(payload)?),
            AivStatus::MESSAGE_ID => Messages::AivStatus(AivStatus::try_from(payload)?),
            Aiw::MESSAGE_ID => Messages::Aiw(Aiw::try_from(payload)?),
            DiStatus::MESSAGE_ID => Messages::DiStatus(DiStatus::try_from(payload)?),
            Llp::MESSAGE_ID => Messages::Llp(Llp::try_from(payload)?),
            RqControl::MESSAGE_ID => Messages::RqControl(RqControl::try_from(payload)?),
            TestAddFile::MESSAGE_ID => {
                Messages::TestAddFile(TestAddFile::try_from(payload)?)
            }
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// AIT_status
///
/// - Standard ID: 48 (0x30)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct AitStatus {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl AitStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(unsafe {
        StandardId::new_unchecked(0x30)
    });
    /// Construct new AIT_status from values
    pub fn new() -> Result<Self, CanError> {
        let res = Self { raw: [0u8; 8] };
        Ok(res)
    }
    /// Access message payload raw value
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
}
impl core::convert::TryFrom<&[u8]> for AitStatus {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for AitStatus {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for AitStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("AitStatus").finish()
        } else {
            f.debug_tuple("AitStatus").field(&self.raw).finish()
        }
    }
}
/// AIT_meas
///
/// - Standard ID: 49 (0x31)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct AitMeas {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl AitMeas {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(unsafe {
        StandardId::new_unchecked(0x31)
    });
    pub const ADDRESS_MIN: u8 = 0_u8;
    pub const ADDRESS_MAX: u8 = 255_u8;
    pub const CH0_OFFSET_MIN: u8 = 0_u8;
    pub const CH0_OFFSET_MAX: u8 = 15_u8;
    pub const CH0_TC_TYPE_MIN: u8 = 0_u8;
    pub const CH0_TC_TYPE_MAX: u8 = 15_u8;
    pub const CH0_VALUE_MIN: f32 = -300_f32;
    pub const CH0_VALUE_MAX: f32 = 2000_f32;
    pub const CH0_STATUS_MIN: u8 = 0_u8;
    pub const CH0_STATUS_MAX: u8 = 15_u8;
    pub const CH1_TC_TYPE_MIN: u8 = 0_u8;
    pub const CH1_TC_TYPE_MAX: u8 = 15_u8;
    pub const CH1_VALUE_MIN: f32 = -300_f32;
    pub const CH1_VALUE_MAX: f32 = 2000_f32;
    pub const CH1_STATUS_MIN: u8 = 0_u8;
    pub const CH1_STATUS_MAX: u8 = 15_u8;
    /// Construct new AIT_meas from values
    pub fn new(
        address: u8,
        ch0_offset: u8,
        ch0_tc_type: u8,
        ch0_value: f32,
        ch0_status: u8,
        ch1_tc_type: u8,
        ch1_value: f32,
        ch1_status: u8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_address(address)?;
        res.set_ch0_offset(ch0_offset)?;
        res.set_ch0_tc_type(ch0_tc_type)?;
        res.set_ch0_value(ch0_value)?;
        res.set_ch0_status(ch0_status)?;
        res.set_ch1_tc_type(ch1_tc_type)?;
        res.set_ch1_value(ch1_value)?;
        res.set_ch1_status(ch1_status)?;
        Ok(res)
    }
    /// Access message payload raw value
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// address
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn address(&self) -> u8 {
        self.address_raw()
    }
    /// Get raw value of address
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn address_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of address
    #[inline(always)]
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
        Ok(())
    }
    /// ch0_offset
    ///
    /// Offset of channel in this message
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch0_offset(&self) -> u8 {
        self.ch0_offset_raw()
    }
    /// Get raw value of ch0_offset
    ///
    /// - Start bit: 8
    /// - Signal size: 4 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch0_offset_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[8..12].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of ch0_offset
    #[inline(always)]
    pub fn set_ch0_offset(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[8..12].store_le(value);
        Ok(())
    }
    /// ch0_tc_type
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch0_tc_type(&self) -> AitMeasCh0TcType {
        let signal = self.raw.view_bits::<Lsb0>()[12..16].load_le::<u8>();
        match signal {
            0 => AitMeasCh0TcType::K,
            1 => AitMeasCh0TcType::J,
            2 => AitMeasCh0TcType::N,
            3 => AitMeasCh0TcType::R,
            4 => AitMeasCh0TcType::S,
            5 => AitMeasCh0TcType::B,
            6 => AitMeasCh0TcType::T,
            7 => AitMeasCh0TcType::E,
            _ => AitMeasCh0TcType::_Other(self.ch0_tc_type_raw()),
        }
    }
    /// Get raw value of ch0_tc_type
    ///
    /// - Start bit: 12
    /// - Signal size: 4 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch0_tc_type_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[12..16].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of ch0_tc_type
    #[inline(always)]
    pub fn set_ch0_tc_type(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[12..16].store_le(value);
        Ok(())
    }
    /// ch0_value
    ///
    /// - Min: -300
    /// - Max: 2000
    /// - Unit: "deg"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch0_value(&self) -> f32 {
        self.ch0_value_raw()
    }
    /// Get raw value of ch0_value
    ///
    /// - Start bit: 16
    /// - Signal size: 18 bits
    /// - Factor: 0.01
    /// - Offset: -300
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch0_value_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[16..34].load_le::<u32>();
        let factor = 0.01_f32;
        let offset = -300_f32;
        (signal as f32) * factor + offset
    }
    /// Set value of ch0_value
    #[inline(always)]
    pub fn set_ch0_value(&mut self, value: f32) -> Result<(), CanError> {
        if value < -300_f32 || 2000_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            });
        }
        let factor = 0.01_f32;
        let offset = -300_f32;
        let value = ((value - offset) / factor) as u32;
        self.raw.view_bits_mut::<Lsb0>()[16..34].store_le(value);
        Ok(())
    }
    /// ch0_status
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch0_status(&self) -> u8 {
        self.ch0_status_raw()
    }
    /// Get raw value of ch0_status
    ///
    /// - Start bit: 34
    /// - Signal size: 4 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch0_status_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[34..38].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of ch0_status
    #[inline(always)]
    pub fn set_ch0_status(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[34..38].store_le(value);
        Ok(())
    }
    /// ch1_tc_type
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch1_tc_type(&self) -> AitMeasCh1TcType {
        let signal = self.raw.view_bits::<Lsb0>()[38..42].load_le::<u8>();
        match signal {
            0 => AitMeasCh1TcType::K,
            1 => AitMeasCh1TcType::J,
            2 => AitMeasCh1TcType::N,
            3 => AitMeasCh1TcType::R,
            4 => AitMeasCh1TcType::S,
            5 => AitMeasCh1TcType::B,
            6 => AitMeasCh1TcType::T,
            7 => AitMeasCh1TcType::E,
            _ => AitMeasCh1TcType::_Other(self.ch1_tc_type_raw()),
        }
    }
    /// Get raw value of ch1_tc_type
    ///
    /// - Start bit: 38
    /// - Signal size: 4 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch1_tc_type_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[38..42].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of ch1_tc_type
    #[inline(always)]
    pub fn set_ch1_tc_type(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[38..42].store_le(value);
        Ok(())
    }
    /// ch1_value
    ///
    /// - Min: -300
    /// - Max: 2000
    /// - Unit: "deg"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch1_value(&self) -> f32 {
        self.ch1_value_raw()
    }
    /// Get raw value of ch1_value
    ///
    /// - Start bit: 42
    /// - Signal size: 18 bits
    /// - Factor: 0.01
    /// - Offset: -300
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch1_value_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[42..60].load_le::<u32>();
        let factor = 0.01_f32;
        let offset = -300_f32;
        (signal as f32) * factor + offset
    }
    /// Set value of ch1_value
    #[inline(always)]
    pub fn set_ch1_value(&mut self, value: f32) -> Result<(), CanError> {
        if value < -300_f32 || 2000_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            });
        }
        let factor = 0.01_f32;
        let offset = -300_f32;
        let value = ((value - offset) / factor) as u32;
        self.raw.view_bits_mut::<Lsb0>()[42..60].store_le(value);
        Ok(())
    }
    /// ch1_status
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch1_status(&self) -> u8 {
        self.ch1_status_raw()
    }
    /// Get raw value of ch1_status
    ///
    /// - Start bit: 60
    /// - Signal size: 4 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch1_status_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[60..64].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of ch1_status
    #[inline(always)]
    pub fn set_ch1_status(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: AitMeas::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[60..64].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for AitMeas {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for AitMeas {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for AitMeas {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("AitMeas")
                .field("address", &self.address())
                .field("ch0_offset", &self.ch0_offset())
                .field("ch0_tc_type", &self.ch0_tc_type())
                .field("ch0_value", &self.ch0_value())
                .field("ch0_status", &self.ch0_status())
                .field("ch1_tc_type", &self.ch1_tc_type())
                .field("ch1_value", &self.ch1_value())
                .field("ch1_status", &self.ch1_status())
                .finish()
        } else {
            f.debug_tuple("AitMeas").field(&self.raw).finish()
        }
    }
}
/// Defined values for ch1_tc_type
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
pub enum AitMeasCh1TcType {
    K,
    J,
    N,
    R,
    S,
    B,
    T,
    E,
    _Other(u8),
}
impl From<AitMeasCh1TcType> for u8 {
    fn from(val: AitMeasCh1TcType) -> u8 {
        match val {
            AitMeasCh1TcType::K => 0,
            AitMeasCh1TcType::J => 1,
            AitMeasCh1TcType::N => 2,
            AitMeasCh1TcType::R => 3,
            AitMeasCh1TcType::S => 4,
            AitMeasCh1TcType::B => 5,
            AitMeasCh1TcType::T => 6,
            AitMeasCh1TcType::E => 7,
            AitMeasCh1TcType::_Other(x) => x,
        }
    }
}
/// Defined values for ch0_tc_type
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
pub enum AitMeasCh0TcType {
    K,
    J,
    N,
    R,
    S,
    B,
    T,
    E,
    _Other(u8),
}
impl From<AitMeasCh0TcType> for u8 {
    fn from(val: AitMeasCh0TcType) -> u8 {
        match val {
            AitMeasCh0TcType::K => 0,
            AitMeasCh0TcType::J => 1,
            AitMeasCh0TcType::N => 2,
            AitMeasCh0TcType::R => 3,
            AitMeasCh0TcType::S => 4,
            AitMeasCh0TcType::B => 5,
            AitMeasCh0TcType::T => 6,
            AitMeasCh0TcType::E => 7,
            AitMeasCh0TcType::_Other(x) => x,
        }
    }
}
/// AIV_status
///
/// - Standard ID: 64 (0x40)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct AivStatus {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl AivStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(unsafe {
        StandardId::new_unchecked(0x40)
    });
    pub const ADDRESS_MIN: u8 = 0_u8;
    pub const ADDRESS_MAX: u8 = 255_u8;
    pub const CHANNEL_MIN: u8 = 0_u8;
    pub const CHANNEL_MAX: u8 = 15_u8;
    pub const VALUE_MIN: i32 = 0_i32;
    pub const VALUE_MAX: i32 = 0_i32;
    /// Construct new AIV_status from values
    pub fn new(address: u8, channel: u8, value: i32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_address(address)?;
        res.set_channel(channel)?;
        res.set_value(value)?;
        Ok(res)
    }
    /// Access message payload raw value
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// address
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn address(&self) -> u8 {
        self.address_raw()
    }
    /// Get raw value of address
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn address_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of address
    #[inline(always)]
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: AivStatus::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: AivStatus::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
        Ok(())
    }
    /// channel
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn channel(&self) -> u8 {
        self.channel_raw()
    }
    /// Get raw value of channel
    ///
    /// - Start bit: 8
    /// - Signal size: 4 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn channel_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[8..12].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of channel
    #[inline(always)]
    pub fn set_channel(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: AivStatus::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: AivStatus::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[8..12].store_le(value);
        Ok(())
    }
    /// value
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn value(&self) -> i32 {
        self.value_raw()
    }
    /// Get raw value of value
    ///
    /// - Start bit: 16
    /// - Signal size: 32 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn value_raw(&self) -> i32 {
        let signal = self.raw.view_bits::<Lsb0>()[16..48].load_le::<i32>();
        let factor = 1;
        let signal = signal as i32;
        i32::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of value
    #[inline(always)]
    pub fn set_value(&mut self, value: i32) -> Result<(), CanError> {
        if value < 0_i32 || 0_i32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: AivStatus::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: AivStatus::MESSAGE_ID,
            })?;
        let value = (value / factor) as i32;
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Lsb0>()[16..48].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for AivStatus {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for AivStatus {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for AivStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("AivStatus")
                .field("address", &self.address())
                .field("channel", &self.channel())
                .field("value", &self.value())
                .finish()
        } else {
            f.debug_tuple("AivStatus").field(&self.raw).finish()
        }
    }
}
/// AIW
///
/// - Standard ID: 80 (0x50)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct Aiw {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl Aiw {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(unsafe {
        StandardId::new_unchecked(0x50)
    });
    pub const ADDRESS_MIN: u8 = 0_u8;
    pub const ADDRESS_MAX: u8 = 255_u8;
    pub const CHANNEL_MIN: u8 = 0_u8;
    pub const CHANNEL_MAX: u8 = 15_u8;
    pub const VALUE_MIN: u32 = 0_u32;
    pub const VALUE_MAX: u32 = 0_u32;
    /// Construct new AIW from values
    pub fn new(address: u8, channel: u8, value: u32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_address(address)?;
        res.set_channel(channel)?;
        res.set_value(value)?;
        Ok(res)
    }
    /// Access message payload raw value
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// address
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn address(&self) -> u8 {
        self.address_raw()
    }
    /// Get raw value of address
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn address_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of address
    #[inline(always)]
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: Aiw::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: Aiw::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
        Ok(())
    }
    /// channel
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn channel(&self) -> u8 {
        self.channel_raw()
    }
    /// Get raw value of channel
    ///
    /// - Start bit: 8
    /// - Signal size: 4 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn channel_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[8..12].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of channel
    #[inline(always)]
    pub fn set_channel(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: Aiw::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: Aiw::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[8..12].store_le(value);
        Ok(())
    }
    /// value
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn value(&self) -> u32 {
        self.value_raw()
    }
    /// Get raw value of value
    ///
    /// - Start bit: 16
    /// - Signal size: 32 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw(&self) -> u32 {
        let signal = self.raw.view_bits::<Lsb0>()[16..48].load_le::<u32>();
        let factor = 1;
        u32::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of value
    #[inline(always)]
    pub fn set_value(&mut self, value: u32) -> Result<(), CanError> {
        if value < 0_u32 || 0_u32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: Aiw::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: Aiw::MESSAGE_ID,
            })?;
        let value = (value / factor) as u32;
        self.raw.view_bits_mut::<Lsb0>()[16..48].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Aiw {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for Aiw {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for Aiw {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("Aiw")
                .field("address", &self.address())
                .field("channel", &self.channel())
                .field("value", &self.value())
                .finish()
        } else {
            f.debug_tuple("Aiw").field(&self.raw).finish()
        }
    }
}
/// DI_status
///
/// - Standard ID: 16 (0x10)
/// - Size: 5 bytes
/// - Transmitter: pmio_dix32
#[derive(Clone, Copy)]
pub struct DiStatus {
    raw: [u8; 5],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl DiStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(unsafe {
        StandardId::new_unchecked(0x10)
    });
    pub const ADDRESS_MIN: u8 = 0_u8;
    pub const ADDRESS_MAX: u8 = 255_u8;
    /// Construct new DI_status from values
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
        let mut res = Self { raw: [0u8; 5] };
        res.set_address(address)?;
        res.set_ch00(ch00)?;
        res.set_ch01(ch01)?;
        res.set_ch02(ch02)?;
        res.set_ch03(ch03)?;
        res.set_ch04(ch04)?;
        res.set_ch05(ch05)?;
        res.set_ch06(ch06)?;
        res.set_ch07(ch07)?;
        res.set_ch08(ch08)?;
        res.set_ch09(ch09)?;
        res.set_ch10(ch10)?;
        res.set_ch11(ch11)?;
        res.set_ch12(ch12)?;
        res.set_ch13(ch13)?;
        res.set_ch14(ch14)?;
        res.set_ch15(ch15)?;
        res.set_ch16(ch16)?;
        res.set_ch17(ch17)?;
        res.set_ch18(ch18)?;
        res.set_ch19(ch19)?;
        res.set_ch20(ch20)?;
        res.set_ch21(ch21)?;
        res.set_ch22(ch22)?;
        res.set_ch23(ch23)?;
        res.set_ch24(ch24)?;
        res.set_ch25(ch25)?;
        res.set_ch26(ch26)?;
        res.set_ch27(ch27)?;
        res.set_ch28(ch28)?;
        res.set_ch29(ch29)?;
        res.set_ch30(ch30)?;
        res.set_ch31(ch31)?;
        Ok(res)
    }
    /// Access message payload raw value
    pub fn raw(&self) -> &[u8; 5] {
        &self.raw
    }
    /// address
    ///
    /// Module address
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn address(&self) -> u8 {
        self.address_raw()
    }
    /// Get raw value of address
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn address_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of address
    #[inline(always)]
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: DiStatus::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: DiStatus::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
        Ok(())
    }
    /// ch00
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch00(&self) -> bool {
        self.ch00_raw()
    }
    /// Get raw value of ch00
    ///
    /// - Start bit: 8
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch00_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[8..9].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch00
    #[inline(always)]
    pub fn set_ch00(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[8..9].store_le(value);
        Ok(())
    }
    /// ch01
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch01(&self) -> bool {
        self.ch01_raw()
    }
    /// Get raw value of ch01
    ///
    /// - Start bit: 9
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch01_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[9..10].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch01
    #[inline(always)]
    pub fn set_ch01(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[9..10].store_le(value);
        Ok(())
    }
    /// ch02
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch02(&self) -> bool {
        self.ch02_raw()
    }
    /// Get raw value of ch02
    ///
    /// - Start bit: 10
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch02_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[10..11].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch02
    #[inline(always)]
    pub fn set_ch02(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[10..11].store_le(value);
        Ok(())
    }
    /// ch03
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch03(&self) -> bool {
        self.ch03_raw()
    }
    /// Get raw value of ch03
    ///
    /// - Start bit: 11
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch03_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[11..12].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch03
    #[inline(always)]
    pub fn set_ch03(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[11..12].store_le(value);
        Ok(())
    }
    /// ch04
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch04(&self) -> bool {
        self.ch04_raw()
    }
    /// Get raw value of ch04
    ///
    /// - Start bit: 12
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch04_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[12..13].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch04
    #[inline(always)]
    pub fn set_ch04(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[12..13].store_le(value);
        Ok(())
    }
    /// ch05
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch05(&self) -> bool {
        self.ch05_raw()
    }
    /// Get raw value of ch05
    ///
    /// - Start bit: 13
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch05_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[13..14].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch05
    #[inline(always)]
    pub fn set_ch05(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[13..14].store_le(value);
        Ok(())
    }
    /// ch06
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch06(&self) -> bool {
        self.ch06_raw()
    }
    /// Get raw value of ch06
    ///
    /// - Start bit: 14
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch06_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[14..15].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch06
    #[inline(always)]
    pub fn set_ch06(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[14..15].store_le(value);
        Ok(())
    }
    /// ch07
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch07(&self) -> bool {
        self.ch07_raw()
    }
    /// Get raw value of ch07
    ///
    /// - Start bit: 15
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch07_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[15..16].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch07
    #[inline(always)]
    pub fn set_ch07(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[15..16].store_le(value);
        Ok(())
    }
    /// ch08
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch08(&self) -> bool {
        self.ch08_raw()
    }
    /// Get raw value of ch08
    ///
    /// - Start bit: 16
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch08_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[16..17].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch08
    #[inline(always)]
    pub fn set_ch08(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[16..17].store_le(value);
        Ok(())
    }
    /// ch09
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch09(&self) -> bool {
        self.ch09_raw()
    }
    /// Get raw value of ch09
    ///
    /// - Start bit: 17
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch09_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[17..18].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch09
    #[inline(always)]
    pub fn set_ch09(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[17..18].store_le(value);
        Ok(())
    }
    /// ch10
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch10(&self) -> bool {
        self.ch10_raw()
    }
    /// Get raw value of ch10
    ///
    /// - Start bit: 18
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch10_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[18..19].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch10
    #[inline(always)]
    pub fn set_ch10(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[18..19].store_le(value);
        Ok(())
    }
    /// ch11
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch11(&self) -> bool {
        self.ch11_raw()
    }
    /// Get raw value of ch11
    ///
    /// - Start bit: 19
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch11_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[19..20].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch11
    #[inline(always)]
    pub fn set_ch11(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[19..20].store_le(value);
        Ok(())
    }
    /// ch12
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch12(&self) -> bool {
        self.ch12_raw()
    }
    /// Get raw value of ch12
    ///
    /// - Start bit: 20
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch12_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[20..21].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch12
    #[inline(always)]
    pub fn set_ch12(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[20..21].store_le(value);
        Ok(())
    }
    /// ch13
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch13(&self) -> bool {
        self.ch13_raw()
    }
    /// Get raw value of ch13
    ///
    /// - Start bit: 21
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch13_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[21..22].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch13
    #[inline(always)]
    pub fn set_ch13(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[21..22].store_le(value);
        Ok(())
    }
    /// ch14
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch14(&self) -> bool {
        self.ch14_raw()
    }
    /// Get raw value of ch14
    ///
    /// - Start bit: 22
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch14_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[22..23].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch14
    #[inline(always)]
    pub fn set_ch14(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[22..23].store_le(value);
        Ok(())
    }
    /// ch15
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch15(&self) -> bool {
        self.ch15_raw()
    }
    /// Get raw value of ch15
    ///
    /// - Start bit: 23
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch15_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[23..24].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch15
    #[inline(always)]
    pub fn set_ch15(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[23..24].store_le(value);
        Ok(())
    }
    /// ch16
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch16(&self) -> bool {
        self.ch16_raw()
    }
    /// Get raw value of ch16
    ///
    /// - Start bit: 24
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch16_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[24..25].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch16
    #[inline(always)]
    pub fn set_ch16(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[24..25].store_le(value);
        Ok(())
    }
    /// ch17
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch17(&self) -> bool {
        self.ch17_raw()
    }
    /// Get raw value of ch17
    ///
    /// - Start bit: 25
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch17_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[25..26].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch17
    #[inline(always)]
    pub fn set_ch17(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[25..26].store_le(value);
        Ok(())
    }
    /// ch18
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch18(&self) -> bool {
        self.ch18_raw()
    }
    /// Get raw value of ch18
    ///
    /// - Start bit: 26
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch18_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[26..27].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch18
    #[inline(always)]
    pub fn set_ch18(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[26..27].store_le(value);
        Ok(())
    }
    /// ch19
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch19(&self) -> bool {
        self.ch19_raw()
    }
    /// Get raw value of ch19
    ///
    /// - Start bit: 27
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch19_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[27..28].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch19
    #[inline(always)]
    pub fn set_ch19(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[27..28].store_le(value);
        Ok(())
    }
    /// ch20
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch20(&self) -> bool {
        self.ch20_raw()
    }
    /// Get raw value of ch20
    ///
    /// - Start bit: 28
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch20_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[28..29].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch20
    #[inline(always)]
    pub fn set_ch20(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[28..29].store_le(value);
        Ok(())
    }
    /// ch21
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch21(&self) -> bool {
        self.ch21_raw()
    }
    /// Get raw value of ch21
    ///
    /// - Start bit: 29
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch21_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[29..30].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch21
    #[inline(always)]
    pub fn set_ch21(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[29..30].store_le(value);
        Ok(())
    }
    /// ch22
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch22(&self) -> bool {
        self.ch22_raw()
    }
    /// Get raw value of ch22
    ///
    /// - Start bit: 30
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch22_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[30..31].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch22
    #[inline(always)]
    pub fn set_ch22(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[30..31].store_le(value);
        Ok(())
    }
    /// ch23
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch23(&self) -> bool {
        self.ch23_raw()
    }
    /// Get raw value of ch23
    ///
    /// - Start bit: 31
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch23_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[31..32].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch23
    #[inline(always)]
    pub fn set_ch23(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[31..32].store_le(value);
        Ok(())
    }
    /// ch24
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch24(&self) -> bool {
        self.ch24_raw()
    }
    /// Get raw value of ch24
    ///
    /// - Start bit: 32
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch24_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[32..33].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch24
    #[inline(always)]
    pub fn set_ch24(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[32..33].store_le(value);
        Ok(())
    }
    /// ch25
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch25(&self) -> bool {
        self.ch25_raw()
    }
    /// Get raw value of ch25
    ///
    /// - Start bit: 33
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch25_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[33..34].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch25
    #[inline(always)]
    pub fn set_ch25(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[33..34].store_le(value);
        Ok(())
    }
    /// ch26
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch26(&self) -> bool {
        self.ch26_raw()
    }
    /// Get raw value of ch26
    ///
    /// - Start bit: 34
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch26_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[34..35].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch26
    #[inline(always)]
    pub fn set_ch26(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[34..35].store_le(value);
        Ok(())
    }
    /// ch27
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch27(&self) -> bool {
        self.ch27_raw()
    }
    /// Get raw value of ch27
    ///
    /// - Start bit: 35
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch27_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[35..36].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch27
    #[inline(always)]
    pub fn set_ch27(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[35..36].store_le(value);
        Ok(())
    }
    /// ch28
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch28(&self) -> bool {
        self.ch28_raw()
    }
    /// Get raw value of ch28
    ///
    /// - Start bit: 36
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch28_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[36..37].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch28
    #[inline(always)]
    pub fn set_ch28(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[36..37].store_le(value);
        Ok(())
    }
    /// ch29
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch29(&self) -> bool {
        self.ch29_raw()
    }
    /// Get raw value of ch29
    ///
    /// - Start bit: 37
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch29_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[37..38].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch29
    #[inline(always)]
    pub fn set_ch29(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[37..38].store_le(value);
        Ok(())
    }
    /// ch30
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch30(&self) -> bool {
        self.ch30_raw()
    }
    /// Get raw value of ch30
    ///
    /// - Start bit: 38
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch30_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[38..39].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch30
    #[inline(always)]
    pub fn set_ch30(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[38..39].store_le(value);
        Ok(())
    }
    /// ch31
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch31(&self) -> bool {
        self.ch31_raw()
    }
    /// Get raw value of ch31
    ///
    /// - Start bit: 39
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch31_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[39..40].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch31
    #[inline(always)]
    pub fn set_ch31(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[39..40].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for DiStatus {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 5 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 5];
        raw.copy_from_slice(&payload[..5]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for DiStatus {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for DiStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("DiStatus")
                .field("address", &self.address())
                .field("ch00", &self.ch00())
                .field("ch01", &self.ch01())
                .field("ch02", &self.ch02())
                .field("ch03", &self.ch03())
                .field("ch04", &self.ch04())
                .field("ch05", &self.ch05())
                .field("ch06", &self.ch06())
                .field("ch07", &self.ch07())
                .field("ch08", &self.ch08())
                .field("ch09", &self.ch09())
                .field("ch10", &self.ch10())
                .field("ch11", &self.ch11())
                .field("ch12", &self.ch12())
                .field("ch13", &self.ch13())
                .field("ch14", &self.ch14())
                .field("ch15", &self.ch15())
                .field("ch16", &self.ch16())
                .field("ch17", &self.ch17())
                .field("ch18", &self.ch18())
                .field("ch19", &self.ch19())
                .field("ch20", &self.ch20())
                .field("ch21", &self.ch21())
                .field("ch22", &self.ch22())
                .field("ch23", &self.ch23())
                .field("ch24", &self.ch24())
                .field("ch25", &self.ch25())
                .field("ch26", &self.ch26())
                .field("ch27", &self.ch27())
                .field("ch28", &self.ch28())
                .field("ch29", &self.ch29())
                .field("ch30", &self.ch30())
                .field("ch31", &self.ch31())
                .finish()
        } else {
            f.debug_tuple("DiStatus").field(&self.raw).finish()
        }
    }
}
/// LLP
///
/// - Standard ID: 0 (0x0)
/// - Size: 8 bytes
/// - Transmitter: node
///
/// 12312312
#[derive(Clone, Copy)]
pub struct Llp {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl Llp {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(unsafe {
        StandardId::new_unchecked(0x0)
    });
    pub const ADDRESS_MIN: u8 = 0_u8;
    pub const ADDRESS_MAX: u8 = 255_u8;
    /// Construct new LLP from values
    pub fn new(address: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_address(address)?;
        Ok(res)
    }
    /// Access message payload raw value
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// address
    ///
    /// Module address
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn address(&self) -> u8 {
        self.address_raw()
    }
    /// Get raw value of address
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn address_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of address
    #[inline(always)]
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: Llp::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: Llp::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Llp {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for Llp {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for Llp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("Llp").field("address", &self.address()).finish()
        } else {
            f.debug_tuple("Llp").field(&self.raw).finish()
        }
    }
}
/// RQ_control
///
/// - Standard ID: 32 (0x20)
/// - Size: 2 bytes
#[derive(Clone, Copy)]
pub struct RqControl {
    raw: [u8; 2],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl RqControl {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(unsafe {
        StandardId::new_unchecked(0x20)
    });
    pub const ADDRESS_MIN: u8 = 0_u8;
    pub const ADDRESS_MAX: u8 = 255_u8;
    /// Construct new RQ_control from values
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
        let mut res = Self { raw: [0u8; 2] };
        res.set_address(address)?;
        res.set_ch0(ch0)?;
        res.set_ch1(ch1)?;
        res.set_ch2(ch2)?;
        res.set_ch3(ch3)?;
        res.set_ch4(ch4)?;
        res.set_ch5(ch5)?;
        res.set_ch6(ch6)?;
        res.set_ch7(ch7)?;
        Ok(res)
    }
    /// Access message payload raw value
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// address
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn address(&self) -> u8 {
        self.address_raw()
    }
    /// Get raw value of address
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn address_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>();
        let factor = 1;
        u8::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Set value of address
    #[inline(always)]
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: RqControl::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(0)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: RqControl::MESSAGE_ID,
            })?;
        let value = (value / factor) as u8;
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
        Ok(())
    }
    /// ch0
    ///
    /// Set CH0 state
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch0(&self) -> bool {
        self.ch0_raw()
    }
    /// Get raw value of ch0
    ///
    /// - Start bit: 8
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch0_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[8..9].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch0
    #[inline(always)]
    pub fn set_ch0(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[8..9].store_le(value);
        Ok(())
    }
    /// ch1
    ///
    /// Set CH1 state
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch1(&self) -> bool {
        self.ch1_raw()
    }
    /// Get raw value of ch1
    ///
    /// - Start bit: 9
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch1_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[9..10].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch1
    #[inline(always)]
    pub fn set_ch1(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[9..10].store_le(value);
        Ok(())
    }
    /// ch2
    ///
    /// Set CH2 state
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch2(&self) -> bool {
        self.ch2_raw()
    }
    /// Get raw value of ch2
    ///
    /// - Start bit: 10
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch2_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[10..11].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch2
    #[inline(always)]
    pub fn set_ch2(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[10..11].store_le(value);
        Ok(())
    }
    /// ch3
    ///
    /// Set CH3 state
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch3(&self) -> bool {
        self.ch3_raw()
    }
    /// Get raw value of ch3
    ///
    /// - Start bit: 11
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch3_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[11..12].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch3
    #[inline(always)]
    pub fn set_ch3(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[11..12].store_le(value);
        Ok(())
    }
    /// ch4
    ///
    /// Set CH4 state
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch4(&self) -> bool {
        self.ch4_raw()
    }
    /// Get raw value of ch4
    ///
    /// - Start bit: 12
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch4_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[12..13].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch4
    #[inline(always)]
    pub fn set_ch4(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[12..13].store_le(value);
        Ok(())
    }
    /// ch5
    ///
    /// Set CH5 state
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch5(&self) -> bool {
        self.ch5_raw()
    }
    /// Get raw value of ch5
    ///
    /// - Start bit: 13
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch5_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[13..14].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch5
    #[inline(always)]
    pub fn set_ch5(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[13..14].store_le(value);
        Ok(())
    }
    /// ch6
    ///
    /// Set CH6 state
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch6(&self) -> bool {
        self.ch6_raw()
    }
    /// Get raw value of ch6
    ///
    /// - Start bit: 14
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch6_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[14..15].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch6
    #[inline(always)]
    pub fn set_ch6(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[14..15].store_le(value);
        Ok(())
    }
    /// ch7
    ///
    /// Set CH7 state
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn ch7(&self) -> bool {
        self.ch7_raw()
    }
    /// Get raw value of ch7
    ///
    /// - Start bit: 15
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch7_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[15..16].load_le::<u8>();
        signal == 1
    }
    /// Set value of ch7
    #[inline(always)]
    pub fn set_ch7(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[15..16].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for RqControl {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for RqControl {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for RqControl {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("RqControl")
                .field("address", &self.address())
                .field("ch0", &self.ch0())
                .field("ch1", &self.ch1())
                .field("ch2", &self.ch2())
                .field("ch3", &self.ch3())
                .field("ch4", &self.ch4())
                .field("ch5", &self.ch5())
                .field("ch6", &self.ch6())
                .field("ch7", &self.ch7())
                .finish()
        } else {
            f.debug_tuple("RqControl").field(&self.raw).finish()
        }
    }
}
/// test_add_file
///
/// - Standard ID: 99 (0x63)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct TestAddFile {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl TestAddFile {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(unsafe {
        StandardId::new_unchecked(0x63)
    });
    /// Construct new test_add_file from values
    pub fn new() -> Result<Self, CanError> {
        let res = Self { raw: [0u8; 8] };
        Ok(res)
    }
    /// Access message payload raw value
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
}
impl core::convert::TryFrom<&[u8]> for TestAddFile {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for TestAddFile {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for TestAddFile {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("TestAddFile").finish()
        } else {
            f.debug_tuple("TestAddFile").field(&self.raw).finish()
        }
    }
}
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanError {
    UnknownMessageId(embedded_can::Id),
    /// Signal parameter is not within the range
    /// defined in the dbc
    ParameterOutOfRange {
        /// dbc message id
        message_id: embedded_can::Id,
    },
    InvalidPayloadSize,
    /// Multiplexor value not defined in the dbc
    InvalidMultiplexor {
        /// dbc message id
        message_id: embedded_can::Id,
        /// Multiplexor value not defined in the dbc
        multiplexor: u16,
    },
}
impl core::fmt::Display for CanError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
