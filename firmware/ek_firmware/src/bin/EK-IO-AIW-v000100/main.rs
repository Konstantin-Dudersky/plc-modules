//! Прошивка для модуля EKIO-AIW-v0.1.0

mod cfg_derive;
mod cfg_esp_can;
mod cfg_esp_spi_master;
mod cfg_inject_single;
mod cfg_logger;
mod msg;

use std::time::Duration;

use esp_idf_svc::{hal::peripherals::Peripherals, sys::link_patches};
use rsiot::{
    executor::{ComponentExecutor, ComponentExecutorConfig},
    logging::LogConfig,
};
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

    let spi = peripherals.spi2;
    let pin_spi_miso = peripherals.pins.gpio2.into();
    let pin_spi_mosi = peripherals.pins.gpio3.into();
    let pin_spi_sck = peripherals.pins.gpio4.into();
    let pin_spi_cs = peripherals.pins.gpio5.into();
    let can = peripherals.can;
    let pin_can_tx = peripherals.pins.gpio0.into();
    let pin_can_rx = peripherals.pins.gpio1.into();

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
            .add_cmp(cfg_esp_spi_master::cmp(
                spi,
                pin_spi_miso,
                pin_spi_mosi,
                pin_spi_sck,
                pin_spi_cs,
            ))
            .add_cmp(cfg_logger::cmp())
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
