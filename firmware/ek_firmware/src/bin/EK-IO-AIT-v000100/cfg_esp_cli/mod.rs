use clap::{Parser, Subcommand, ValueEnum};
use esp_idf_svc::hal::{
    gpio::AnyIOPin,
    usb_serial::{UsbDMinGpio, UsbDPlusGpio, USB_SERIAL},
};

use rsiot::components::cmp_esp_cli::{CliProcessResult, EspCli};

// use crate::esp_cli::{EspCli, FnParseResult};

/// Конфигурация прошивки микроконтроллера
#[derive(Parser, Debug)]
#[command(
    version = "0.1.0",
    about = "Настройка прошивки",
    long_about = None,
    bin_name = "config",
)]
pub struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Вывести значение настроек
    Print,

    /// Настройки CAN
    Can {
        /// Адрес модуля
        #[arg(short, long)]
        address: Option<u8>,

        /// Скорость шины
        #[arg(short, long)]
        speed: Option<CanSpeed>,
    },

    /// Сохранить настройки и продолжить загрузку микроконтроллера
    Save,

    /// Выйти из настроек без сохранения
    Exit,
}

#[derive(Clone, Debug, ValueEnum)]
enum CanSpeed {
    #[value(name = "1_000_000")]
    _1_000_000,
    #[value(name = "800_000")]
    _800_000,
    #[value(name = "500_000")]
    _500_000,
    #[value(name = "250_000")]
    _250_000,
    #[value(name = "125_000")]
    _125_000,
    #[value(name = "100_000")]
    _100_000,
    #[value(name = "50_000")]
    _50_000,
    #[value(name = "20_000")]
    _20_000,
    #[value(name = "10_000")]
    _10_000,
}

#[derive(Debug, Clone)]
pub struct Config {}

pub fn cmp(
    usb_serial: USB_SERIAL<'static>,
    pin_usb_d_min: UsbDMinGpio<'static>,
    pin_usb_d_plus: UsbDPlusGpio<'static>,
    pin_start_cli: AnyIOPin<'static>,
) -> EspCli<Args, Config> {
    EspCli::<Args, Config> {
        usb_serial,
        pin_usb_d_min,
        pin_usb_d_plus,
        pin_start_cli,
        saved_config: Config {},
        fn_process: |args: Args, _config| {
            match args.command {
                Commands::Print => println!("ere"),
                Commands::Can { address, speed: _ } => println!("can address: {:?}", address),
                Commands::Save => return CliProcessResult::Exit,
                Commands::Exit => return CliProcessResult::Exit,
            }

            CliProcessResult::Continue
        },
    }
}
