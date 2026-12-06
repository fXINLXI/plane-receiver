#![no_std]
#![no_main]

use embedded_hal::PwmPin;
use panic_halt as _;
use rp_pico::{
    entry,
    hal::{self, pac, usb::UsbBus},
};
use usb_device::{class_prelude::UsbBusAllocator, prelude::*};
use usbd_serial::SerialPort;

#[entry]
fn main() -> ! {
    let mut p = pac::Peripherals::take().unwrap();
    let mut wd = hal::Watchdog::new(p.WATCHDOG);
    let c = hal::clocks::init_clocks_and_plls(
        rp_pico::XOSC_CRYSTAL_FREQ,
        p.XOSC,
        p.CLOCKS,
        p.PLL_SYS,
        p.PLL_USB,
        &mut p.RESETS,
        &mut wd,
    )
    .ok()
    .unwrap();

    let bus = UsbBusAllocator::new(UsbBus::new(
        p.USBCTRL_REGS,
        p.USBCTRL_DPRAM,
        c.usb_clock,
        true,
        &mut p.RESETS,
    ));

    let sio = hal::Sio::new(p.SIO);

    let pins = rp_pico::Pins::new(p.IO_BANK0, p.PADS_BANK0, sio.gpio_bank0, &mut p.RESETS);

    let slices = hal::pwm::Slices::new(p.PWM, &mut p.RESETS);
    let mut pwm = slices.pwm7;
    pwm.set_div_int(64); // 125 MHz / 64 = 1 953 125 Hz
    pwm.set_top(39061); // okres 39062 taktów = 50 Hz
    pwm.enable();

    let mut s = SerialPort::new(&bus);
    let mut d = UsbDeviceBuilder::new(&bus, UsbVidPid(0x16c0, 0x27dd))
        .device_class(2)
        .build();

    let mut buf = [0u8; 64];

    let ch = &mut pwm.channel_b;
    ch.output_to(pins.gpio15);
    let _ = ch.set_duty(2930);

    let mut state = 1;

    loop {
        if d.poll(&mut [&mut s]) {
            if let Ok(n) = s.read(&mut buf) {
                let _ = ch.set_duty(1953 * (1 + state));
                state = (state + 1) % 2
            }
        }
    }
}
