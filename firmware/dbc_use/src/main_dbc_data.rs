pub use dbc_data::*;

#[derive(DbcData, Debug)]
#[dbc_file = "output.dbc"]
enum CanMsg {
    pmio_dix32_status,
}

fn main() {
    let mut pmio_dix32_status = pmio_dix32_status {
        address: 159,
        ch00: true,
        ch01: true,
        ch02: false,
        ch03: false,
        ch04: false,
        ch05: false,
        ch06: false,
        ch07: false,
        ch08: false,
        ch09: false,
        ch10: false,
        ch11: false,
        ch12: false,
        ch13: false,
        ch14: false,
        ch15: false,
        ch16: false,
        ch17: false,
        ch18: false,
        ch19: false,
        ch20: false,
        ch21: false,
        ch22: false,
        ch23: false,
        ch24: false,
        ch25: false,
        ch26: false,
        ch27: false,
        ch28: false,
        ch29: false,
        ch30: false,
        ch31: true,
    };

    // let mut pdu: [u8; 5] = [0u8; 5];
    let mut pdu = vec![0u8; pmio_dix32_status::DLC as usize];
    pmio_dix32_status.encode(&mut pdu);

    println!("{:?}", pdu);

    let mut pmio_dix32_status_decode = pmio_dix32_status::default();
    pmio_dix32_status_decode.decode(&pdu);

    println!("{:?}", pmio_dix32_status_decode)
}
