#![no_std]
#![no_main]

#[allow(dead_code)]
mod draw;
mod lcd;
mod touch;

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f1xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    let mut dp = pac::Peripherals::take().unwrap();

    // FSMC 不属于普通 GPIO，先单独打开它的时钟。
    <pac::FSMC as stm32f1xx_hal::rcc::Enable>::enable(&mut dp.RCC);
    let mut flash = dp.FLASH.constrain();
    let mut rcc = stm32f1xx_hal::rcc::RccExt::constrain(dp.RCC).freeze(
        stm32f1xx_hal::rcc::Config::hse(8.MHz())
            .sysclk(72.MHz())
            .pclk1(36.MHz()),
        &mut flash.acr,
    );
    let clocks = rcc.clocks;

    let mut gpio_b = dp.GPIOB.split(&mut rcc);
    let mut gpio_d = dp.GPIOD.split(&mut rcc);
    let mut gpio_e = dp.GPIOE.split(&mut rcc);
    let mut gpio_f = dp.GPIOF.split(&mut rcc);
    let mut gpio_g = dp.GPIOG.split(&mut rcc);

    // LCD 背光 PB0，高电平打开。
    let mut backlight = gpio_b.pb0.into_push_pull_output(&mut gpio_b.crl);
    backlight.set_high();

    // NT35310 使用 FSMC 16 位数据总线；配置后由 FSMC 外设自动驱动。
    let _ = gpio_d.pd0.into_alternate_push_pull(&mut gpio_d.crl);
    let _ = gpio_d.pd1.into_alternate_push_pull(&mut gpio_d.crl);
    let _ = gpio_d.pd4.into_alternate_push_pull(&mut gpio_d.crl);
    let _ = gpio_d.pd5.into_alternate_push_pull(&mut gpio_d.crl);
    let _ = gpio_d.pd8.into_alternate_push_pull(&mut gpio_d.crh);
    let _ = gpio_d.pd9.into_alternate_push_pull(&mut gpio_d.crh);
    let _ = gpio_d.pd10.into_alternate_push_pull(&mut gpio_d.crh);
    let _ = gpio_d.pd14.into_alternate_push_pull(&mut gpio_d.crh);
    let _ = gpio_d.pd15.into_alternate_push_pull(&mut gpio_d.crh);
    let _ = gpio_e.pe7.into_alternate_push_pull(&mut gpio_e.crl);
    let _ = gpio_e.pe8.into_alternate_push_pull(&mut gpio_e.crh);
    let _ = gpio_e.pe9.into_alternate_push_pull(&mut gpio_e.crh);
    let _ = gpio_e.pe10.into_alternate_push_pull(&mut gpio_e.crh);
    let _ = gpio_e.pe11.into_alternate_push_pull(&mut gpio_e.crh);
    let _ = gpio_e.pe12.into_alternate_push_pull(&mut gpio_e.crh);
    let _ = gpio_e.pe13.into_alternate_push_pull(&mut gpio_e.crh);
    let _ = gpio_e.pe14.into_alternate_push_pull(&mut gpio_e.crh);
    let _ = gpio_e.pe15.into_alternate_push_pull(&mut gpio_e.crh);
    let _ = gpio_g.pg0.into_alternate_push_pull(&mut gpio_g.crl);
    let _ = gpio_g.pg12.into_alternate_push_pull(&mut gpio_g.crh);

    let mut lcd = lcd::Lcd::init();
    lcd::draw_face(&mut lcd);

    // LED0 接 PB5，低电平点亮；它与 UI 显示相同的触摸状态。
    let mut status_led = gpio_b.pb5.into_push_pull_output(&mut gpio_b.crl);
    status_led.set_high();

    // ATK-MD0350 的 XPT2046 接口，使用 GPIO 模拟 SPI。
    let touch_clk = gpio_b.pb1.into_push_pull_output(&mut gpio_b.crl);
    let touch_mosi = gpio_f.pf9.into_push_pull_output(&mut gpio_f.crh);
    let touch_miso = gpio_b.pb2.into_floating_input(&mut gpio_b.crl);
    let touch_cs = gpio_f.pf11.into_push_pull_output(&mut gpio_f.crh);
    let mut touch = touch::Xpt2046::new(
        touch_clk,
        touch_mosi,
        touch_miso,
        touch_cs,
        clocks.sysclk().raw(),
    );

    let mut was_pressed = false;
    loop {
        let is_pressed = touch.is_pressed();

        if is_pressed {
            status_led.set_low();
        } else {
            status_led.set_high();
        }

        // 仅在状态改变时重绘，避免持续刷新导致闪烁和无谓的总线写入。
        if is_pressed != was_pressed {
            lcd::draw_expression(&mut lcd, is_pressed);
            was_pressed = is_pressed;
        }

        cortex_m::asm::delay(clocks.sysclk().raw() / 100);
    }
}
