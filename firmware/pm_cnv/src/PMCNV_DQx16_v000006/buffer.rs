use bitvec::{order::Msb0, view::BitView};
use rsiot::components_config::{i2c_master::I2cAddress, master_device::BufferBound};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Buffer {
    pub address: I2cAddress,
    pub write: Write,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Write {
    pub ch00: bool,
    pub ch01: bool,
    pub ch02: bool,
    pub ch03: bool,
    pub ch04: bool,
    pub ch05: bool,
    pub ch06: bool,
    pub ch07: bool,
    pub ch08: bool,
    pub ch09: bool,
    pub ch10: bool,
    pub ch11: bool,
    pub ch12: bool,
    pub ch13: bool,
    pub ch14: bool,
    pub ch15: bool,
}
impl Write {
    pub fn reg_a(&self) -> u8 {
        let mut byte = 0;
        let byte_view = byte.view_bits_mut::<Msb0>();
        byte_view.set(0, self.ch08);
        byte_view.set(1, self.ch09);
        byte_view.set(2, self.ch10);
        byte_view.set(3, self.ch11);
        byte_view.set(4, self.ch12);
        byte_view.set(5, self.ch13);
        byte_view.set(6, self.ch14);
        byte_view.set(7, self.ch15);
        byte
    }

    pub fn reg_b(&self) -> u8 {
        let mut byte = 0;
        let byte_view = byte.view_bits_mut::<Msb0>();
        byte_view.set(0, self.ch00);
        byte_view.set(1, self.ch01);
        byte_view.set(2, self.ch02);
        byte_view.set(3, self.ch03);
        byte_view.set(4, self.ch04);
        byte_view.set(5, self.ch05);
        byte_view.set(6, self.ch06);
        byte_view.set(7, self.ch07);
        byte
    }
}

impl BufferBound for Buffer {}
