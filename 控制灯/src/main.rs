#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f1xx_hal::{pac, prelude::*, timer::Timer};

#[entry]
fn main() -> ! {
    // CPU 内核外设：本项目使用 SysTick 作为统一节拍。
    let cp = cortex_m::Peripherals::take().unwrap();

    // STM32F103 的设备外设：RCC、GPIOA/B/E 等。
    let dp = pac::Peripherals::take().unwrap();
    let mut rcc = dp.RCC.constrain();

    let mut gpio_a = dp.GPIOA.split(&mut rcc);
    let mut gpio_b = dp.GPIOB.split(&mut rcc);
    let mut gpio_e = dp.GPIOE.split(&mut rcc);

    // 板载 LED：它们都是低电平点亮。
    // LED0 (red)   -> PB5
    // LED1 (green) -> PE5
    let mut led0 = gpio_b.pb5.into_push_pull_output(&mut gpio_b.crl);
    let mut led1 = gpio_e.pe5.into_push_pull_output(&mut gpio_e.crl);
    led0.set_high(); // 初始熄灭
    led1.set_high(); // 初始熄灭

    // 板载实体按键：KEY0/KEY1 按下时为低电平。
    // KEY0 -> PE4, KEY1 -> PE3
    let key0 = gpio_e.pe4.into_pull_up_input(&mut gpio_e.crl);
    let key1 = gpio_e.pe3.into_pull_up_input(&mut gpio_e.crl);

    // WK_UP 的接法相反：按下时为高电平。
    // WK_UP -> PA0
    let key_up = gpio_a.pa0.into_pull_down_input(&mut gpio_a.crl);

    // TPAD 是板载电容触摸区域，连接 PA1。
    // 它不是普通按键；后续实现电容测量时再配置其工作模式。
    // let tpad = gpio_a.pa1;

    // 20 Hz 表示每 50 ms 一次基础节拍。
    let mut timer = Timer::syst(cp.SYST, &rcc.clocks).counter_hz();
    timer.start(20.Hz()).unwrap();

    // 核心逻辑：
    loop {
        nb::block!(timer.wait()).unwrap();
        if key0.is_low() {
            led0.toggle();
        }

        if key1.is_low() {
            led1.toggle();
        }
    }
}
