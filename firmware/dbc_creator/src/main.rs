//! Example: Creating a DBC file programmatically.
//!
//! This example demonstrates how to create a DBC file from scratch using
//! the builder pattern for all components.

use dbc_rs::{ByteOrder, DbcBuilder, MessageBuilder, NodesBuilder, SignalBuilder, VersionBuilder};

fn main() -> Result<(), dbc_rs::Error> {
    // Create version "1.0" using builder
    let version = VersionBuilder::new().version("1.0");

    // Create nodes: ECM and TCM using builder
    let nodes = NodesBuilder::new().add_node("node");

    // Create DBC with all components using the builder pattern
    let dbc = DbcBuilder::new()
        .version(version)
        .nodes(nodes)
        .add_messages([
            MessageBuilder::new()
                .id(0x77)
                .name("pmio_dix32")
                .dlc(8)
                .sender("node")
                .add_signals([
                    SignalBuilder::new()
                        .name("module_address")
                        .start_bit(0)
                        .length(8)
                        .byte_order(ByteOrder::LittleEndian)
                        .unsigned(true)
                        .factor(1.0)
                        .offset(0.0)
                        .min(0.0)
                        .max(255.0)
                        .unit(""),
                    SignalBuilder::new()
                        .name("ch00")
                        .start_bit(8)
                        .length(1)
                        .byte_order(ByteOrder::LittleEndian)
                        .unsigned(true)
                        .factor(1.0)
                        .offset(0.0)
                        .min(0.0)
                        .max(1.0)
                        .unit(""),
                    SignalBuilder::new()
                        .name("ch01")
                        .start_bit(9)
                        .length(1)
                        .byte_order(ByteOrder::LittleEndian)
                        .unsigned(true)
                        .factor(1.0)
                        .offset(0.0)
                        .min(0.0)
                        .max(1.0)
                        .unit(""),
                ]),
            MessageBuilder::new()
                .id(0x78)
                .name("pmcp_llp")
                .dlc(4)
                .sender("node")
                .add_signal(
                    SignalBuilder::new()
                        .name("Watchdog")
                        .start_bit(0)
                        .length(1)
                        .byte_order(ByteOrder::BigEndian)
                        .unsigned(true)
                        .factor(1.0)
                        .offset(0.0)
                        .min(0.0)
                        .max(1.0)
                        .unit(""),
                ),
        ])
        .build()?;

    // Verify the created DBC
    println!(
        "Created DBC with version: {}",
        dbc.version().map(|v| v.to_string()).unwrap_or_default()
    );
    println!("Nodes: {}", dbc.nodes());
    println!("Messages: {}", dbc.messages().len());

    for msg in dbc.messages().iter() {
        println!(
            "  Message {} (ID: {}, DLC: {}, Sender: {})",
            msg.name(),
            msg.id(),
            msg.dlc(),
            msg.sender()
        );
        for sig in msg.signals().iter() {
            println!(
                "    Signal {}: {}|{}@{} (factor: {}, offset: {}) [{:.1}|{:.1}] \"{}\"",
                sig.name(),
                sig.start_bit(),
                sig.length(),
                if sig.byte_order() == ByteOrder::LittleEndian {
                    "1"
                } else {
                    "0"
                },
                sig.factor(),
                sig.offset(),
                sig.min(),
                sig.max(),
                sig.unit().unwrap_or("")
            );
        }
    }

    // The DBC object is now ready to use
    // You can access messages, signals, and other data through the getter methods

    // Save the DBC to a file
    let dbc_string = dbc.to_dbc_string();
    std::fs::write("output.dbc", dbc_string)
        .map_err(|_| dbc_rs::Error::Decoding("Failed to write file"))?;
    println!("\nDBC file saved to 'output.dbc'");

    Ok(())
}
