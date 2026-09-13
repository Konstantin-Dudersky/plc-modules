//! Прошивка для модуля EKIO-AIT-v0.1.0

mod cfg_derive;
mod cfg_esp_can;
mod cfg_esp_cli;
mod cfg_esp_i2c_master;
mod cfg_inject_single;
// mod cfg_logger;
mod msg;

use std::time::Duration;

use esp_idf_svc::{hal::peripherals::Peripherals, sys::link_patches};
use rsiot::executor::{ComponentExecutor, ComponentExecutorConfig};
use rsiot::logging::LogConfig;
use tokio::task::LocalSet;
use tracing::level_filters::LevelFilter;

use msg::*;

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    link_patches();

    LogConfig {
        esp_filter_level: LevelFilter::INFO,
    }
    .run()?;

    // ESP -----------------------------------------------------------------------------------------
    let peripherals = Peripherals::take()?;

    // I2
    let i2c0 = peripherals.i2c0;
    let pin_sda = peripherals.pins.gpio3.into();
    let pin_scl = peripherals.pins.gpio4.into();

    // CAN
    let can = peripherals.can;
    let pin_can_tx = peripherals.pins.gpio0.into();
    let pin_can_rx = peripherals.pins.gpio1.into();

    // USB
    let pin_usb_d_min = peripherals.pins.gpio18;
    let pin_usb_d_plus = peripherals.pins.gpio19;
    let pin_start_cli = peripherals.pins.gpio9.into();

    // CLI -----------------------------------------------------------------------------------------
    let esp_cli = cfg_esp_cli::cmp(
        peripherals.usb_serial,
        pin_usb_d_min,
        pin_usb_d_plus,
        pin_start_cli,
    );

    esp_cli.run().await?;

    // Executor ------------------------------------------------------------------------------------
    let executor_config = ComponentExecutorConfig::<Msg> {
        buffer_size: 10,
        fn_auth: |msg, _| Some(msg),
        delay_publish: Duration::from_millis(100),
        fn_tokio_metrics: |_| None,
    };

    let stg = Stg { module_address: 0 };

    let local_set = LocalSet::new();

    local_set.spawn_local(async move {
        ComponentExecutor::<Msg>::new(executor_config)
            .add_cmp(cfg_esp_i2c_master::cmp(i2c0, pin_sda, pin_scl))
            .add_cmp(cfg_derive::cmp())
            .add_cmp(cfg_esp_can::cmp(stg, can, pin_can_tx, pin_can_rx))
            .add_cmp(cfg_inject_single::cmp())
            .wait_result()
            .await?;

        Ok(()) as anyhow::Result<()>
    });
    local_set.await;

    Ok(())
}

#[derive(Clone, Copy)]
struct Stg {
    module_address: u8,
}
