use core::str;
use esp_idf_hal::delay::Delay;
use esp_idf_hal::gpio::*;
use esp_idf_hal::prelude::*;
use esp_idf_hal::uart::*;
use esp_idf_sys as _;

fn main() {
    esp_idf_svc::sys::link_patches();

    // Peripherals init
    let peripherals = match Peripherals::take() {
        Ok(p) => p,
        Err(_e) => return,
    };
    let pins = peripherals.pins;

    // LED on GPIO5
    let mut led = match PinDriver::output(pins.gpio5) {
        Ok(driver) => driver,
        Err(_e) => return,
    };

    let _ = led.set_high();
    let _ = led.set_low();

    let delay = Delay::new_default();

    // UART0 = USB serial (TX=GPIO1, RX=GPIO3)
    let config = UartConfig::new().baudrate(Hertz(115200));
    let uart = match UartDriver::new(
        peripherals.uart0,
        pins.gpio1, // TX
        pins.gpio3, // RX
        Option::<AnyIOPin>::None,
        Option::<AnyIOPin>::None,
        &config,
    ) {
        Ok(uart) => uart,
        Err(_e) => return, // Early return on UART error
    };

    if uart.write(b"ESP32 Ready\r\nAvailable commands: 1 - ON, 0 - OFF, 5 - Status\r\n").is_err() {
        return; // Early return if initial write fails
    }

    
    let mut buf = [0u8; 64];
    loop {
        match uart.read(&mut buf, 1000) {
            Ok(len) if len > 0 => {
                if len == buf.len() {
                    let _ = uart.write(b"Input too long\r\n");
                    continue;
                }
                // Debug: Print raw buffer as hex
                let mut hex_buf = [0u8; 256]; // Enough for "Raw buffer: " + hex bytes
                let mut pos = 0;
                let prefix = b"Raw buffer: ";
                hex_buf[pos..pos + prefix.len()].copy_from_slice(prefix);
                pos += prefix.len();
                for &byte in &buf[..len] {
                    let hex = b"0123456789abcdef";
                    hex_buf[pos] = hex[(byte >> 4) as usize];
                    hex_buf[pos + 1] = hex[(byte & 0xF) as usize];
                    hex_buf[pos + 2] = b' ';
                    pos += 3;
                }
                hex_buf[pos] = b'\r';
                hex_buf[pos + 1] = b'\n';
                let _ = uart.write(&hex_buf[..pos + 2]);

                match str::from_utf8(&buf[..len]) {
                    Ok(cmd) => {
                        // Debug: Print converted string
                        let _ = uart.write(b"Converted: ");
                        let _ = uart.write(cmd.as_bytes());
                        let _ = uart.write(b"\r\n");

                        // Process trimmed command
                        let trimmed = cmd.trim_matches(|c| c == ' ' || c == '\r' || c == '\n');
                        // Debug: Print trimmed string
                        let _ = uart.write(b"Trimmed: ");
                        let _ = uart.write(trimmed.as_bytes());
                        let _ = uart.write(b"\r\n");
                        // Action select
                        match trimmed {
                            "1" => {
                                let _ = led.set_high();
                                let _ = uart.write(b"Command: ON, LED ON\r\n");
                            }
                            "0" => {
                                let _ = led.set_low();
                                let _ = uart.write(b"Command: OFF, LED OFF\r\n");
                            }
                            "5" => {
                                let state = if led.is_set_high() {
                                    "ON\r\n"
                                } else {
                                    "OFF\r\n"
                                };
                                let _ = uart.write(state.as_bytes());
                            }
                            _ => {
                                let _ = uart.write(b"Unknown command\r\n");
                            }
                        }
                    }
                    Err(_e) => {
                        let _ = uart.write(b"Invalid UTF-8 input\r\n");
                    }
                }
            }
            Ok(_) => {}
            Err(_e) => {
                let _ = uart.write(b"Read error\r\n");
            }
        }
        delay.delay_ms(100u32);
    }
}
