// Generated code!
#![allow(unused_comparisons, unreachable_patterns)]
#![allow(clippy::let_and_return, clippy::eq_op)]
#![allow(clippy::excessive_precision, clippy::manual_range_contains, clippy::absurd_extreme_comparisons)]
#![deny(clippy::arithmetic_side_effects)]

//! Message definitions from file `"output.dbc"`
//!
//! - Version: `Version("")`

use core::ops::BitOr;
use bitvec::prelude::*;
#[cfg(feature = "arb")]
use arbitrary::{Arbitrary, Unstructured};

/// All messages
#[derive(Clone)]
#[cfg_attr(feature = "debug", derive(Debug))]
pub enum Messages {
    /// pmio_dix32
    PmioDix32(PmioDix32),
    /// pmcp_llp
    PmcpLlp(PmcpLlp),
    /// pmio_dix32_status
    PmioDix32Status(PmioDix32Status),
}

impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: u32, payload: &[u8]) -> Result<Self, CanError> {
        
        let res = match id {
            119 => Messages::PmioDix32(PmioDix32::try_from(payload)?),
            120 => Messages::PmcpLlp(PmcpLlp::try_from(payload)?),
            2147483648 => Messages::PmioDix32Status(PmioDix32Status::try_from(payload)?),
            n => return Err(CanError::UnknownMessageId(n)),
        };
        Ok(res)
    }
}

/// pmio_dix32
///
/// - ID: 119 (0x77)
/// - Size: 8 bytes
/// - Transmitter: node
#[derive(Clone, Copy)]
pub struct PmioDix32 {
    raw: [u8; 8],
}

impl PmioDix32 {
    pub const MESSAGE_ID: u32 = 119;
    
    pub const MODULE_ADDRESS_MIN: u8 = 0_u8;
    pub const MODULE_ADDRESS_MAX: u8 = 255_u8;
    
    /// Construct new pmio_dix32 from values
    pub fn new(module_address: u8, ch00: bool, ch01: bool) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_module_address(module_address)?;
        res.set_ch00(ch00)?;
        res.set_ch01(ch01)?;
        Ok(res)
    }
    
    /// Access message payload raw value
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    
    /// module_address
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        self.module_address_raw()
    }
    
    /// Get raw value of module_address
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_address_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>();
        
        signal
    }
    
    /// Set value of module_address
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 119 });
        }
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
    
}

impl core::convert::TryFrom<&[u8]> for PmioDix32 {
    type Error = CanError;
    
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 { return Err(CanError::InvalidPayloadSize); }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for PmioDix32 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("PmioDix32")
                .field("module_address", &self.module_address())
                .field("ch00", &self.ch00())
                .field("ch01", &self.ch01())
            .finish()
        } else {
            f.debug_tuple("PmioDix32").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for PmioDix32 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let module_address = u.int_in_range(0..=255)?;
        let ch00 = u.int_in_range(0..=1)? == 1;
        let ch01 = u.int_in_range(0..=1)? == 1;
        PmioDix32::new(module_address,ch00,ch01).map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// pmcp_llp
///
/// - ID: 120 (0x78)
/// - Size: 8 bytes
/// - Transmitter: node
#[derive(Clone, Copy)]
pub struct PmcpLlp {
    raw: [u8; 8],
}

impl PmcpLlp {
    pub const MESSAGE_ID: u32 = 120;
    
    pub const CH00_MIN: i32 = 0_i32;
    pub const CH00_MAX: i32 = 1000_i32;
    
    /// Construct new pmcp_llp from values
    pub fn new(ch00: i32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_ch00(ch00)?;
        Ok(res)
    }
    
    /// Access message payload raw value
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    
    /// ch00
    ///
    /// - Min: 0
    /// - Max: 1000
    /// - Unit: ""
    /// - Receivers: node
    #[inline(always)]
    pub fn ch00(&self) -> i32 {
        self.ch00_raw()
    }
    
    /// Get raw value of ch00
    ///
    /// - Start bit: 0
    /// - Signal size: 32 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn ch00_raw(&self) -> i32 {
        let signal = self.raw.view_bits::<Lsb0>()[0..32].load_le::<u32>();
        
        let signal  = i32::from_ne_bytes(signal.to_ne_bytes());
        signal
    }
    
    /// Set value of ch00
    #[inline(always)]
    pub fn set_ch00(&mut self, value: i32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_i32 || 1000_i32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 120 });
        }
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Lsb0>()[0..32].store_le(value);
        Ok(())
    }
    
}

impl core::convert::TryFrom<&[u8]> for PmcpLlp {
    type Error = CanError;
    
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 { return Err(CanError::InvalidPayloadSize); }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for PmcpLlp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("PmcpLlp")
                .field("ch00", &self.ch00())
            .finish()
        } else {
            f.debug_tuple("PmcpLlp").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for PmcpLlp {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let ch00 = u.int_in_range(0..=1000)?;
        PmcpLlp::new(ch00).map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// pmio_dix32_status
///
/// - ID: 2147483648 (0x80000000)
/// - Size: 5 bytes
/// - Transmitter: pmio_dix32
#[derive(Clone, Copy)]
pub struct PmioDix32Status {
    raw: [u8; 5],
}

impl PmioDix32Status {
    pub const MESSAGE_ID: u32 = 2147483648;
    
    pub const ADDRESS_MIN: u8 = 0_u8;
    pub const ADDRESS_MAX: u8 = 1_u8;
    
    /// Construct new pmio_dix32_status from values
    pub fn new(address: u8, ch00: bool, ch01: bool, ch02: bool, ch03: bool, ch04: bool, ch05: bool, ch06: bool, ch07: bool, ch08: bool, ch09: bool, ch10: bool, ch11: bool, ch12: bool, ch13: bool, ch14: bool, ch15: bool, ch16: bool, ch17: bool, ch18: bool, ch19: bool, ch20: bool, ch21: bool, ch22: bool, ch23: bool, ch24: bool, ch25: bool, ch26: bool, ch27: bool, ch28: bool, ch29: bool, ch30: bool, ch31: bool) -> Result<Self, CanError> {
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
    /// Ð�Ð´Ñ€ÐµÑ�_Ð¼Ð¾Ð´ÑƒÐ»Ñ�
    ///
    /// - Min: 0
    /// - Max: 1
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
        
        signal
    }
    
    /// Set value of address
    #[inline(always)]
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 1_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 2147483648 });
        }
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

impl core::convert::TryFrom<&[u8]> for PmioDix32Status {
    type Error = CanError;
    
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 5 { return Err(CanError::InvalidPayloadSize); }
        let mut raw = [0u8; 5];
        raw.copy_from_slice(&payload[..5]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for PmioDix32Status {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("PmioDix32Status")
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
            f.debug_tuple("PmioDix32Status").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for PmioDix32Status {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let address = u.int_in_range(0..=1)?;
        let ch00 = u.int_in_range(0..=1)? == 1;
        let ch01 = u.int_in_range(0..=1)? == 1;
        let ch02 = u.int_in_range(0..=1)? == 1;
        let ch03 = u.int_in_range(0..=1)? == 1;
        let ch04 = u.int_in_range(0..=1)? == 1;
        let ch05 = u.int_in_range(0..=1)? == 1;
        let ch06 = u.int_in_range(0..=1)? == 1;
        let ch07 = u.int_in_range(0..=1)? == 1;
        let ch08 = u.int_in_range(0..=1)? == 1;
        let ch09 = u.int_in_range(0..=1)? == 1;
        let ch10 = u.int_in_range(0..=1)? == 1;
        let ch11 = u.int_in_range(0..=1)? == 1;
        let ch12 = u.int_in_range(0..=1)? == 1;
        let ch13 = u.int_in_range(0..=1)? == 1;
        let ch14 = u.int_in_range(0..=1)? == 1;
        let ch15 = u.int_in_range(0..=1)? == 1;
        let ch16 = u.int_in_range(0..=1)? == 1;
        let ch17 = u.int_in_range(0..=1)? == 1;
        let ch18 = u.int_in_range(0..=1)? == 1;
        let ch19 = u.int_in_range(0..=1)? == 1;
        let ch20 = u.int_in_range(0..=1)? == 1;
        let ch21 = u.int_in_range(0..=1)? == 1;
        let ch22 = u.int_in_range(0..=1)? == 1;
        let ch23 = u.int_in_range(0..=1)? == 1;
        let ch24 = u.int_in_range(0..=1)? == 1;
        let ch25 = u.int_in_range(0..=1)? == 1;
        let ch26 = u.int_in_range(0..=1)? == 1;
        let ch27 = u.int_in_range(0..=1)? == 1;
        let ch28 = u.int_in_range(0..=1)? == 1;
        let ch29 = u.int_in_range(0..=1)? == 1;
        let ch30 = u.int_in_range(0..=1)? == 1;
        let ch31 = u.int_in_range(0..=1)? == 1;
        PmioDix32Status::new(address,ch00,ch01,ch02,ch03,ch04,ch05,ch06,ch07,ch08,ch09,ch10,ch11,ch12,ch13,ch14,ch15,ch16,ch17,ch18,ch19,ch20,ch21,ch22,ch23,ch24,ch25,ch26,ch27,ch28,ch29,ch30,ch31).map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}


/// This is just to make testing easier
#[allow(dead_code)]
fn main() {}

#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(any(feature = "debug", feature = "std"), derive(Debug))]
pub enum CanError {
    UnknownMessageId(u32),
    /// Signal parameter is not within the range
    /// defined in the dbc
    ParameterOutOfRange {
        /// dbc message id
        message_id: u32,
    },
    InvalidPayloadSize,
    /// Multiplexor value not defined in the dbc
    InvalidMultiplexor {
        /// dbc message id
        message_id: u32,
        /// Multiplexor value not defined in the dbc
        multiplexor: u16,
    },
}

#[cfg(feature = "std")]
use std::error::Error;
#[cfg(feature = "std")]
use std::fmt;

#[cfg(feature = "std")]
impl fmt::Display for CanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[cfg(feature = "std")]
impl Error for CanError {}
#[cfg(feature = "arb")]
trait UnstructuredFloatExt {
    fn float_in_range(&mut self, range: core::ops::RangeInclusive<f32>) -> arbitrary::Result<f32>;
}

#[cfg(feature = "arb")]
impl UnstructuredFloatExt for arbitrary::Unstructured<'_> {
    fn float_in_range(&mut self, range: core::ops::RangeInclusive<f32>) -> arbitrary::Result<f32> {
        let min = range.start();
        let max = range.end();
        let steps = u32::MAX;
        let factor = (max - min) / (steps as f32);
        let random_int: u32 = self.int_in_range(0..=steps)?;
        let random = min + factor * (random_int as f32);
        Ok(random)
    }
}

