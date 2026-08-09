//! XPT2046 电阻触摸驱动。
//!
//! 正点原子的参考代码使用 GPIO 手动产生 SPI 时序。本项目目前读取 Z1
//! 压力通道判断是否按下；X/Y 坐标与校准留给下一阶段实现。

use embedded_hal::digital::v2::{InputPin, OutputPin};

pub struct Xpt2046<CLK, MOSI, MISO, CS> {
    clk: CLK,
    mosi: MOSI,
    miso: MISO,
    cs: CS,
    z1_baseline: u16,
    z1_idle_min: u16,
    z1_idle_max: u16,
}

impl<CLK, MOSI, MISO, CS> Xpt2046<CLK, MOSI, MISO, CS>
where
    CLK: OutputPin,
    MOSI: OutputPin,
    MISO: InputPin,
    CS: OutputPin,
{
    /// 初始化接口并采集约一秒的空载基线。
    ///
    /// 调用期间不能触摸屏幕，否则触摸值会被误当成空载值。
    pub fn new(mut clk: CLK, mut mosi: MOSI, miso: MISO, mut cs: CS, sysclk_hz: u32) -> Self {
        let _ = clk.set_low();
        let _ = mosi.set_low();
        let _ = cs.set_high();

        let mut touch = Self {
            clk,
            mosi,
            miso,
            cs,
            z1_baseline: 0,
            z1_idle_min: u16::MAX,
            z1_idle_max: 0,
        };

        let mut sum = 0u32;
        for _ in 0..64 {
            let z1 = touch.read_adc(0xB0);
            sum += u32::from(z1);
            touch.z1_idle_min = touch.z1_idle_min.min(z1);
            touch.z1_idle_max = touch.z1_idle_max.max(z1);
            cortex_m::asm::delay(sysclk_hz / 64);
        }
        touch.z1_baseline = (sum / 64) as u16;
        touch
    }

    /// 判断当前是否正在按压屏幕。
    ///
    /// 同时检查相对平均值的变化和是否越过空载波动范围，避免把总线抖动
    /// 或固定空载读数误判成触摸。
    pub fn is_pressed(&mut self) -> bool {
        let z1 = self.read_adc(0xB0);
        let changed_from_average = z1.abs_diff(self.z1_baseline) > 120;
        let outside_idle_range =
            z1 < self.z1_idle_min.saturating_sub(40) || z1 > self.z1_idle_max.saturating_add(40);
        changed_from_average && outside_idle_range
    }

    /// 严格按照厂家 XPT2046/ADS7846 例程读取一次 12 位 ADC。
    fn read_adc(&mut self, mut command: u8) -> u16 {
        let _ = self.clk.set_low();
        let _ = self.mosi.set_low();
        let _ = self.cs.set_low();

        // 命令高位先发；XPT2046 在时钟上升沿采样 DIN。
        for _ in 0..8 {
            if command & 0x80 != 0 {
                let _ = self.mosi.set_high();
            } else {
                let _ = self.mosi.set_low();
            }
            command <<= 1;
            let _ = self.clk.set_low();
            delay_us_approx();
            let _ = self.clk.set_high();
        }

        // 最长转换时间约 6us；再给一个时钟清除 BUSY。
        for _ in 0..6 {
            delay_us_approx();
        }
        let _ = self.clk.set_low();
        delay_us_approx();
        let _ = self.clk.set_high();
        delay_us_approx();
        let _ = self.clk.set_low();

        let mut value = 0u16;
        for _ in 0..16 {
            value <<= 1;
            let _ = self.clk.set_low();
            delay_us_approx();
            let _ = self.clk.set_high();
            if self.miso.is_high().unwrap_or(false) {
                value |= 1;
            }
        }

        let _ = self.cs.set_high();
        value >> 4
    }
}

/// 72MHz 系统时钟下保守地制造约 1us 的 GPIO 建立/保持时间。
fn delay_us_approx() {
    for _ in 0..18 {
        cortex_m::asm::nop();
    }
}
