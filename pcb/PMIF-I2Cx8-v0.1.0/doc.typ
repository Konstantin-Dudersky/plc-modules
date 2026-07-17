#import "../doc/functions.typ": i2c, listing
#import "../doc/load_pcb_data.typ": load_pcb_data
#import "../doc/table_options.typ": bom_options, table_options

#let article = "PMIFC-I2Cx8"
#let version = "0.1.0"

#pagebreak()

== #article - Подключение 8 устройств по I2C <PMIFC-I2Cx8>

https://arduino.stackexchange.com/questions/33174/detecting-i2c-transfer-with-led

#figure(
  caption: "Адрес микросхемы TCA9548",
  table(
    columns: (auto, auto, auto, auto),
    align: (center, center, center, center),

    "A2", "A1", "A0", "Адрес",
    "-", "-", "-", "0x70",
    "-", "-", "+", "0x71",
    "-", "+", "-", "0x72",
    "-", "+", "+", "0x73",
    "+", "-", "-", "0x74",
    "+", "-", "+", "0x75",
    "+", "+", "-", "0x76",
    "+", "+", "+", "0x77",
  ),
)<TCA9548_address>

=== Подключение по #i2c

Проверка работы из консоли. Устройство с адресом 0x70.

#let code = ```sh
# Проверить доступность
i2cdetect -y 0

# Открыть каналы с 0 по 7
i2ctransfer -y 0 w1@0x70 0x01
i2ctransfer -y 0 w1@0x70 0x02
i2ctransfer -y 0 w1@0x70 0x04
i2ctransfer -y 0 w1@0x70 0x08
i2ctransfer -y 0 w1@0x70 0x10
i2ctransfer -y 0 w1@0x70 0x20
i2ctransfer -y 0 w1@0x70 0x40
i2ctransfer -y 0 w1@0x70 0x80

# Открыть все каналы
i2ctransfer -y 0 w1@0x70 0xFF

# Закрыть все каналы
i2ctransfer -y 0 w1@0x70 0x00
```
#listing(
  content: code,
  caption: [Проверка работы из консоли],
  label: <pmcnv_dq16src_i2c_test>,
  breakable: true,
)

=== Опции

#let options = (
  (
    desc: "Количество каналов",
    choices: (
      (name: "1", desc: "1 канал", price: 777),
      (name: "2", desc: "2 канала", price: 777),
      (name: "3", desc: "3 канала", price: 777),
      (name: "4", desc: "4 канала", price: 777),
      (name: "5", desc: "5 каналов", price: 777),
      (name: "6", desc: "6 каналов", price: 777),
      (name: "7", desc: "7 каналов", price: 777),
      (name: "8", desc: "8 каналов", price: 777),
    ),
  ),
  (
    desc: "Напряжение и мощность блока питания для подключаемых устройтв",
    choices: (
      (name: "5-1", desc: "Напряжение 5 В, мощность 1 Вт", price: 777),
      (name: "5-2", desc: "Напряжение 5 В, мощность 2 Вт", price: 777),
      (name: "5-3", desc: "Напряжение 5 В, мощность 3 Вт", price: 777),
      (name: "3.3-1", desc: "Напряжение 3.3 В, мощность 1 Вт", price: 777),
      (name: "3.3-2", desc: "Напряжение 3.3 В, мощность 2 Вт", price: 777),
      (name: "3.3-3", desc: "Напряжение 3.3 В, мощность 3 Вт", price: 777),
    ),
  ),
  (
    desc: "Коннекторы шины IBus",
    choices: (
      (name: "T", desc: "Только сверху (top)", price: 0.1),
      (name: "B", desc: "Только снизу (bottom)", price: 0.1),
      (name: "TB", desc: "Сверху и снизу (top + bottom)", price: 0.2),
    ),
  ),
)

#table_options(
  options: options,
  module_name: article,
  base_price: 777,
)

#bom_options(
  article: article,
  version: version,
  options: (
    (name: "1", value: "1"),
    (name: "1", value: "2"),
    (name: "1", value: "3"),
    (name: "1", value: "4"),
    (name: "1", value: "5"),
    (name: "1", value: "6"),
    (name: "1", value: "7"),
    (name: "1", value: "8"),
    (name: "2", value: "5-1"),
    (name: "2", value: "5-2"),
    (name: "2", value: "5-3"),
    (name: "2", value: "3.3-1"),
    (name: "2", value: "3.3-2"),
    (name: "2", value: "3.3-3"),
  ),
)

#load_pcb_data(
  article: article,
  version: version,
)
