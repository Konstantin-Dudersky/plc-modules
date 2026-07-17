use embedded_can::Frame;

#[allow(clippy::too_many_arguments)]
mod can_messages;

fn main() {
    let msg = can_messages::DiStatus::new(
        10, false, false, false, false, false, false, false, false, false, false, false, false,
        false, false, false, false, false, false, false, false, false, false, false, false, false,
        true, false, false, false, false, false, false,
    )
    .unwrap();

    let id = msg.id();
    let msg_ait = can_messages::AitMeas::new(
        0x20,
        0,
        can_messages::AitMeasCh0TcType::K.into(),
        2000.0,
        0,
        can_messages::AitMeasCh1TcType::B.into(),
        2000.0,
        0,
    )
    .unwrap();

    let payload = msg_ait.data();
    println!("{:x?}", payload);

    // декодировать
    let msg = can_messages::Messages::from_can_message(msg_ait.id(), payload).unwrap();

    match msg {
        can_messages::Messages::AitMeas(v) => {
            println!("Value: {:?}; tc_type: {:?}", v.ch0_value(), v.ch0_tc_type())
        }
        _ => {}
    }
}
