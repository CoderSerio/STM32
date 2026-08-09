//! ATK-MD0350 电容触摸控制器。
//!
//! 模块可能安装 FT5206 或 GT9xxx，因此启动时会依次探测两者。
//! PB1/PF9 并不是 STM32 的一组硬件 I²C 引脚，这里与厂家例程一样，
//! 用 GPIO 手动产生 I²C 波形。与厂家例程一致：SCL 推挽，SDA 开漏。

use embedded_hal::digital::v2::{InputPin, OutputPin};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Controller {
    Ft5206,
    Gt9xxx,
}

pub struct CapacitiveTouch<SCL, SDA> {
    scl: SCL,
    sda: SDA,
    controller: Option<Controller>,
}

impl<SCL, SDA> CapacitiveTouch<SCL, SDA>
where
    SCL: OutputPin,
    SDA: OutputPin + InputPin,
{
    pub fn new<RST>(mut scl: SCL, mut sda: SDA, mut rst: RST, sysclk_hz: u32) -> Self
    where
        RST: OutputPin,
    {
        let _ = scl.set_high();
        let _ = sda.set_high();

        // 两种控制器都要求一次硬件复位。
        let _ = rst.set_low();
        cortex_m::asm::delay(sysclk_hz / 50); // 20ms
        let _ = rst.set_high();
        cortex_m::asm::delay(sysclk_hz / 20); // 50ms

        let mut touch = Self {
            scl,
            sda,
            controller: None,
        };

        // GT9xxx 的产品 ID 是 4 个 ASCII 字符，例如 "911\0"。
        let mut gt_id = [0u8; 4];
        if touch.read_gt(0x8140, &mut gt_id) && gt_id.iter().any(|byte| byte.is_ascii_digit()) {
            touch.controller = Some(Controller::Gt9xxx);
            // 厂家初始化序列：软复位，然后回到正常工作模式。
            let _ = touch.write_gt(0x8040, &[0x02]);
            cortex_m::asm::delay(sysclk_hz / 100);
            let _ = touch.write_gt(0x8040, &[0x00]);
            return touch;
        }

        // FT5206 的固件 ID 寄存器通常不是 0x00/0xFF；同时验证触点数寄存器
        // 能收到 ACK，避免把浮空总线误认成芯片。
        let mut ft_id = [0u8; 1];
        let mut points = [0u8; 1];
        if touch.read_ft(0xA6, &mut ft_id) && touch.read_ft(0x02, &mut points) && ft_id[0] != 0xFF {
            touch.controller = Some(Controller::Ft5206);
            let _ = touch.write_ft(0x00, &[0x00]);
            let _ = touch.write_ft(0xA4, &[0x00]);
            let _ = touch.write_ft(0x80, &[22]);
            // 激活周期厂家建议为 12，允许范围是 12..=14。
            let _ = touch.write_ft(0x88, &[12]);
        }

        touch
    }

    pub fn controller(&self) -> Option<Controller> {
        self.controller
    }

    /// 返回当前是否至少有一个触点。
    pub fn is_pressed(&mut self) -> bool {
        match self.controller {
            Some(Controller::Ft5206) => {
                let mut status = [0u8; 1];
                self.read_ft(0x02, &mut status) && status[0] & 0x0F != 0
            }
            Some(Controller::Gt9xxx) => {
                let mut status = [0u8; 1];
                if !self.read_gt(0x814E, &mut status) {
                    return false;
                }
                let pressed = status[0] & 0x80 != 0 && status[0] & 0x0F != 0;
                // GT9xxx 要求主机清零“数据就绪”位，才能上报下一帧。
                if status[0] & 0x80 != 0 {
                    let _ = self.write_gt(0x814E, &[0x00]);
                }
                pressed
            }
            None => false,
        }
    }

    fn read_ft(&mut self, register: u8, data: &mut [u8]) -> bool {
        self.read_register(0x38, &[register], data)
    }

    fn write_ft(&mut self, register: u8, data: &[u8]) -> bool {
        self.write_register(0x38, &[register], data)
    }

    fn read_gt(&mut self, register: u16, data: &mut [u8]) -> bool {
        self.read_register(0x14, &register.to_be_bytes(), data)
    }

    fn write_gt(&mut self, register: u16, data: &[u8]) -> bool {
        self.write_register(0x14, &register.to_be_bytes(), data)
    }

    fn read_register(&mut self, address: u8, register: &[u8], data: &mut [u8]) -> bool {
        self.start();
        if !self.write_byte(address << 1) {
            self.stop();
            return false;
        }
        for &byte in register {
            if !self.write_byte(byte) {
                self.stop();
                return false;
            }
        }
        self.start();
        if !self.write_byte((address << 1) | 1) {
            self.stop();
            return false;
        }
        let last = data.len().saturating_sub(1);
        for (index, byte) in data.iter_mut().enumerate() {
            *byte = self.read_byte(index != last);
        }
        self.stop();
        true
    }

    fn write_register(&mut self, address: u8, register: &[u8], data: &[u8]) -> bool {
        self.start();
        if !self.write_byte(address << 1) {
            self.stop();
            return false;
        }
        for &byte in register.iter().chain(data.iter()) {
            if !self.write_byte(byte) {
                self.stop();
                return false;
            }
        }
        self.stop();
        true
    }

    fn start(&mut self) {
        let _ = self.sda.set_high();
        let _ = self.scl.set_high();
        self.delay();
        let _ = self.sda.set_low();
        self.delay();
        let _ = self.scl.set_low();
    }

    fn stop(&mut self) {
        let _ = self.sda.set_low();
        let _ = self.scl.set_high();
        self.delay();
        let _ = self.sda.set_high();
        self.delay();
    }

    fn write_byte(&mut self, byte: u8) -> bool {
        for bit in (0..8).rev() {
            let _ = if byte & (1 << bit) == 0 {
                self.sda.set_low()
            } else {
                self.sda.set_high()
            };
            self.delay();
            let _ = self.scl.set_high();
            self.delay();
            let _ = self.scl.set_low();
        }

        // 释放 SDA，由从设备在第 9 个时钟把它拉低就是 ACK。
        let _ = self.sda.set_high();
        self.delay();
        let _ = self.scl.set_high();
        self.delay();
        let acknowledged = self.sda.is_low().unwrap_or(false);
        let _ = self.scl.set_low();
        acknowledged
    }

    fn read_byte(&mut self, acknowledge: bool) -> u8 {
        let _ = self.sda.set_high();
        let mut byte = 0u8;
        for _ in 0..8 {
            let _ = self.scl.set_high();
            self.delay();
            byte = (byte << 1) | u8::from(self.sda.is_high().unwrap_or(true));
            let _ = self.scl.set_low();
            self.delay();
        }
        let _ = if acknowledge {
            self.sda.set_low()
        } else {
            self.sda.set_high()
        };
        let _ = self.scl.set_high();
        self.delay();
        let _ = self.scl.set_low();
        let _ = self.sda.set_high();
        byte
    }

    fn delay(&self) {
        // 72MHz 下约为数微秒，速度低于 400kHz，便于第一次排查波形。
        for _ in 0..32 {
            cortex_m::asm::nop();
        }
    }
}
