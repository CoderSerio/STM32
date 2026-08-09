#![no_std]
#![no_main]

#[cfg(feature = "lcd-ui")]
#[allow(dead_code)]
mod draw;
#[cfg(feature = "lcd-ui")]
mod lcd;

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f1xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    let _cp = cortex_m::Peripherals::take().unwrap();
    let mut dp = pac::Peripherals::take().unwrap();
    // FSMC 不属于普通 GPIO，先单独打开它的时钟。
    #[cfg(feature = "lcd-ui")]
    <pac::FSMC as stm32f1xx_hal::rcc::Enable>::enable(&mut dp.RCC);
    let mut flash = dp.FLASH.constrain();
    // 厂家例程以 72MHz 运行；LCD 的 FSMC 时序和上电等待时间也以此为基准。
    let mut rcc = stm32f1xx_hal::rcc::RccExt::constrain(dp.RCC).freeze(
        stm32f1xx_hal::rcc::Config::hse(8.MHz())
            .sysclk(72.MHz())
            .pclk1(36.MHz()),
        &mut flash.acr,
    );
    let clocks = rcc.clocks;

    let mut gpio_b = dp.GPIOB.split(&mut rcc);
    #[cfg(feature = "lcd-ui")]
    let mut gpio_d = dp.GPIOD.split(&mut rcc);
    #[cfg(feature = "lcd-ui")]
    let mut gpio_e = dp.GPIOE.split(&mut rcc);
    let mut gpio_f = dp.GPIOF.split(&mut rcc);
    #[cfg(feature = "lcd-ui")]
    let mut gpio_g = dp.GPIOG.split(&mut rcc);

    // LCD 背光 PB0，高电平打开。
    #[cfg(feature = "lcd-ui")]
    let mut backlight = gpio_b.pb0.into_push_pull_output(&mut gpio_b.crl);
    #[cfg(feature = "lcd-ui")]
    backlight.set_high();

    // NT35310 使用 FSMC 16 位数据总线。
    // 这些引脚配置为复用推挽输出后，由 FSMC 外设自动驱动。
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_d.pd0.into_alternate_push_pull(&mut gpio_d.crl);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_d.pd1.into_alternate_push_pull(&mut gpio_d.crl);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_d.pd4.into_alternate_push_pull(&mut gpio_d.crl);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_d.pd5.into_alternate_push_pull(&mut gpio_d.crl);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_d.pd8.into_alternate_push_pull(&mut gpio_d.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_d.pd9.into_alternate_push_pull(&mut gpio_d.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_d.pd10.into_alternate_push_pull(&mut gpio_d.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_d.pd14.into_alternate_push_pull(&mut gpio_d.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_d.pd15.into_alternate_push_pull(&mut gpio_d.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_e.pe7.into_alternate_push_pull(&mut gpio_e.crl);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_e.pe8.into_alternate_push_pull(&mut gpio_e.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_e.pe9.into_alternate_push_pull(&mut gpio_e.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_e.pe10.into_alternate_push_pull(&mut gpio_e.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_e.pe11.into_alternate_push_pull(&mut gpio_e.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_e.pe12.into_alternate_push_pull(&mut gpio_e.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_e.pe13.into_alternate_push_pull(&mut gpio_e.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_e.pe14.into_alternate_push_pull(&mut gpio_e.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_e.pe15.into_alternate_push_pull(&mut gpio_e.crh);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_g.pg0.into_alternate_push_pull(&mut gpio_g.crl);
    #[cfg(feature = "lcd-ui")]
    let _ = gpio_g.pg12.into_alternate_push_pull(&mut gpio_g.crh);

    #[cfg(feature = "lcd-ui")]
    let mut lcd = lcd::Lcd::init();
    #[cfg(feature = "lcd-ui")]
    lcd::draw_face(&mut lcd);

    // LED0 接在 PB5，并且是低电平点亮。
    let mut status_led = gpio_b.pb5.into_push_pull_output(&mut gpio_b.crl);
    status_led.set_high();

    // 恢复最早已经由实物验证过的 XPT2046 电阻触摸接法。
    // 即使本次只读取 PEN，也必须让 CS 保持高电平，控制器才会释放 PENIRQ。
    let mut touch_clk = gpio_b.pb1.into_push_pull_output(&mut gpio_b.crl);
    let mut touch_mosi = gpio_f.pf9.into_push_pull_output(&mut gpio_f.crh);
    let _touch_miso = gpio_b.pb2.into_floating_input(&mut gpio_b.crl);
    let mut touch_cs = gpio_f.pf11.into_push_pull_output(&mut gpio_f.crh);
    let touch_pen = gpio_f.pf10.into_pull_up_input(&mut gpio_f.crh);

    touch_clk.set_low();
    touch_mosi.set_low();
    touch_cs.set_high();

    // 记录上一轮表情，只在按压状态改变时重绘，避免屏幕不断闪烁。
    let mut was_pressed = false;
    #[cfg(not(feature = "lcd-ui"))]
    let mut heartbeat_ticks = 0u8;

    loop {
        // LED 和 UI 复用同一个状态；XPT2046 的 PENIRQ 是低电平有效。
        let is_pressed = touch_pen.is_low();

        #[cfg(feature = "lcd-ui")]
        if is_pressed {
            status_led.set_low();
        } else {
            status_led.set_high();
        }

        #[cfg(not(feature = "lcd-ui"))]
        if is_pressed {
            // 按住屏幕时常亮。
            status_led.set_low();
        } else {
            // 未按压时约每 500ms 改变一次状态，证明主循环正在运行。
            heartbeat_ticks = heartbeat_ticks.wrapping_add(1);
            if heartbeat_ticks >= 50 {
                status_led.toggle();
                heartbeat_ticks = 0;
            }
        }

        if is_pressed != was_pressed {
            #[cfg(feature = "lcd-ui")]
            lcd::draw_expression(&mut lcd, is_pressed);
            was_pressed = is_pressed;
        }

        // 约 10ms 采样一次；UI 只在状态变化时重绘。
        cortex_m::asm::delay(clocks.sysclk().raw() / 100);
    }
}
