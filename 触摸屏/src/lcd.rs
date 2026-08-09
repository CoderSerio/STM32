//! NT35310 的最小 FSMC LCD 驱动。
//!
//! 正点原子把 LCD 接在 FSMC Bank4、A10：命令地址为 0x6C00_07FE，
//! 数据地址为 0x6C00_07FE + 0x800。这里先实现画图所需的最小命令集。

use crate::draw::{self, Canvas, Color};

const LCD_REG: *mut u16 = 0x6C00_07FE as *mut u16;
const LCD_RAM: *mut u16 = 0x6C00_0800 as *mut u16;

pub struct Lcd;

impl Lcd {
    /// 开启 FSMC Bank4，并让 NT35310 进入 RGB565、320×480 工作状态。
    pub fn init() -> Self {
        unsafe {
            let fsmc = &*stm32f1xx_hal::pac::FSMC::ptr();

            // BCR4：16 位异步 SRAM、允许写操作、启用扩展写时序。
            // 使用具名寄存器，避免把 `bcr(2)`（BCR4）误写成越界的 `bcr(3)`。
            fsmc.bcr4()
                .write(|w| w.bits(1 << 0 | 1 << 4 | 1 << 12 | 1 << 14));
            // BTR4：读数据保持 16 个 HCLK，保证 LCD 有足够建立时间。
            fsmc.btr4().write(|w| w.bits(15 << 8));
            // BWTR4：写数据保持 2 个 HCLK。
            fsmc.bwtr4().write(|w| w.bits(1 << 8));

            // 这组值来自厂家 ATK-MD0350 的 NT35310 例程，不能用其他 LCD 的通用表替代。
            delay_ms(50);
            nt35310_init_sequence();
            write_command(0x36); // 横纵扫描方向：默认竖屏
            write_data(0x00);
        }
        Self
    }

    pub fn clear(&mut self, color: Color) {
        self.set_window(0, 0, 319, 479);
        unsafe {
            for _ in 0..(320 * 480) {
                write_data(color);
            }
        }
    }

    /// 用一次连续显存写入填充矩形。
    ///
    /// 这比通过 `set_pixel` 逐点设置 LCD 窗口快得多，适合局部擦除和刷新表情。
    pub fn fill_rect(&mut self, x: u16, y: u16, width: u16, height: u16, color: Color) {
        if x >= 320 || y >= 480 || width == 0 || height == 0 {
            return;
        }

        let x1 = x.saturating_add(width - 1).min(319);
        let y1 = y.saturating_add(height - 1).min(479);
        self.set_window(x, y, x1, y1);
        let pixel_count = u32::from(x1 - x + 1) * u32::from(y1 - y + 1);

        unsafe {
            for _ in 0..pixel_count {
                write_data(color);
            }
        }
    }

    fn set_window(&mut self, x0: u16, y0: u16, x1: u16, y1: u16) {
        unsafe {
            write_command(0x2A);
            write_data(x0 >> 8);
            write_data(x0 & 0xFF);
            write_data(x1 >> 8);
            write_data(x1 & 0xFF);
            write_command(0x2B);
            write_data(y0 >> 8);
            write_data(y0 & 0xFF);
            write_data(y1 >> 8);
            write_data(y1 & 0xFF);
            write_command(0x2C);
        }
    }
}

impl Canvas for Lcd {
    fn width(&self) -> u16 {
        320
    }
    fn height(&self) -> u16 {
        480
    }

    fn set_pixel(&mut self, x: u16, y: u16, color: Color) {
        if x >= self.width() || y >= self.height() {
            return;
        }
        self.set_window(x, y, x, y);
        unsafe {
            write_data(color);
        }
    }
}

unsafe fn write_command(command: u16) {
    core::ptr::write_volatile(LCD_REG, command);
}

unsafe fn write_data(data: u16) {
    core::ptr::write_volatile(LCD_RAM, data);
}

unsafe fn command_with_data(command: u16, data: &[u8]) {
    write_command(command);
    for &byte in data {
        write_data(u16::from(byte));
    }
}

/// 从厂家 HAL 例程 `lcd_ex_nt35310_reginit` 逐项转写的完整上电与显示配置。
unsafe fn nt35310_init_sequence() {
    command_with_data(0xED, &[0x01, 0xFE]);
    command_with_data(0xEE, &[0xDE, 0x21]);
    command_with_data(0xF1, &[0x01]);
    command_with_data(0xDF, &[0x10]);
    command_with_data(0xC4, &[0x8F]);
    command_with_data(0xC6, &[0x00, 0xE2, 0xE2, 0xE2]);
    command_with_data(0xBF, &[0xAA]);
    command_with_data(
        0xB0,
        &[
            0x0D, 0, 0x0D, 0, 0x11, 0, 0x19, 0, 0x21, 0, 0x2D, 0, 0x3D, 0, 0x5D, 0, 0x5D, 0,
        ],
    );
    command_with_data(0xB1, &[0x80, 0, 0x8B, 0, 0x96, 0]);
    command_with_data(0xB2, &[0, 0, 0x02, 0, 0x03, 0]);
    command_with_data(0xB3, &[0; 24]);
    command_with_data(0xB4, &[0x8B, 0, 0x96, 0, 0xA1, 0]);
    command_with_data(0xB5, &[0x02, 0, 0x03, 0, 0x04, 0]);
    command_with_data(0xB6, &[0, 0]);
    command_with_data(
        0xB7,
        &[
            0, 0, 0x3F, 0, 0x5E, 0, 0x64, 0, 0x8C, 0, 0xAC, 0, 0xDC, 0, 0x70, 0, 0x90, 0, 0xEB, 0,
            0xDC, 0,
        ],
    );
    command_with_data(0xB8, &[0; 8]);
    command_with_data(0xBA, &[0x24, 0, 0, 0]);
    command_with_data(0xC1, &[0x20, 0, 0x54, 0, 0xFF, 0]);
    command_with_data(0xC2, &[0x0A, 0, 0x04, 0]);
    command_with_data(
        0xC3,
        &[
            0x3C, 0, 0x3A, 0, 0x39, 0, 0x37, 0, 0x3C, 0, 0x36, 0, 0x32, 0, 0x2F, 0, 0x2C, 0, 0x29,
            0, 0x26, 0, 0x24, 0, 0x24, 0, 0x23, 0, 0x3C, 0, 0x36, 0, 0x32, 0, 0x2F, 0, 0x2C, 0,
            0x29, 0, 0x26, 0, 0x24, 0, 0x24, 0, 0x23, 0,
        ],
    );
    command_with_data(
        0xC4,
        &[
            0x62, 0, 0x05, 0, 0x84, 0, 0xF0, 0, 0x18, 0, 0xA4, 0, 0x18, 0, 0x50, 0, 0x0C, 0, 0x17,
            0, 0x95, 0, 0xF3, 0, 0xE6, 0,
        ],
    );
    command_with_data(0xC5, &[0x32, 0, 0x44, 0, 0x65, 0, 0x76, 0, 0x88, 0]);
    command_with_data(0xC6, &[0x20, 0, 0x17, 0, 0x01, 0]);
    command_with_data(0xC7, &[0; 4]);
    command_with_data(0xC8, &[0; 4]);
    command_with_data(0xC9, &[0; 16]);
    command_with_data(
        0xE0,
        &[
            0x16, 0, 0x1C, 0, 0x21, 0, 0x36, 0, 0x46, 0, 0x52, 0, 0x64, 0, 0x7A, 0, 0x8B, 0, 0x99,
            0, 0xA8, 0, 0xB9, 0, 0xC4, 0, 0xCA, 0, 0xD2, 0, 0xD9, 0, 0xE0, 0, 0xF3, 0,
        ],
    );
    command_with_data(
        0xE1,
        &[
            0x16, 0, 0x1C, 0, 0x22, 0, 0x36, 0, 0x45, 0, 0x52, 0, 0x64, 0, 0x7A, 0, 0x8B, 0, 0x99,
            0, 0xA8, 0, 0xB9, 0, 0xC4, 0, 0xCA, 0, 0xD2, 0, 0xD8, 0, 0xE0, 0, 0xF3, 0,
        ],
    );
    command_with_data(
        0xE2,
        &[
            0x05, 0, 0x0B, 0, 0x1B, 0, 0x34, 0, 0x44, 0, 0x4F, 0, 0x61, 0, 0x79, 0, 0x88, 0, 0x97,
            0, 0xA6, 0, 0xB7, 0, 0xC2, 0, 0xC7, 0, 0xD1, 0, 0xD6, 0, 0xDD, 0, 0xF3, 0,
        ],
    );
    command_with_data(
        0xE3,
        &[
            0x05, 0, 0x0A, 0, 0x1C, 0, 0x33, 0, 0x44, 0, 0x50, 0, 0x62, 0, 0x78, 0, 0x88, 0, 0x97,
            0, 0xA6, 0, 0xB7, 0, 0xC2, 0, 0xC7, 0, 0xD1, 0, 0xD5, 0, 0xDD, 0, 0xF3, 0,
        ],
    );
    command_with_data(
        0xE4,
        &[
            0x01, 0, 0x01, 0, 0x02, 0, 0x2A, 0, 0x3C, 0, 0x4B, 0, 0x5D, 0, 0x74, 0, 0x84, 0, 0x93,
            0, 0xA2, 0, 0xB3, 0, 0xBE, 0, 0xC4, 0, 0xCD, 0, 0xD3, 0, 0xDD, 0, 0xF3, 0,
        ],
    );
    command_with_data(
        0xE5,
        &[
            0, 0, 0, 0, 0x02, 0, 0x29, 0, 0x3C, 0, 0x4B, 0, 0x5D, 0, 0x74, 0, 0x84, 0, 0x93, 0,
            0xA2, 0, 0xB3, 0, 0xBE, 0, 0xC4, 0, 0xCD, 0, 0xD3, 0, 0xDC, 0, 0xF3, 0,
        ],
    );
    command_with_data(
        0xE6,
        &[
            0x11, 0, 0x34, 0, 0x56, 0, 0x76, 0, 0x77, 0, 0x66, 0, 0x88, 0, 0x99, 0, 0xBB, 0, 0x99,
            0, 0x66, 0, 0x55, 0, 0x55, 0, 0x45, 0, 0x43, 0, 0x44, 0,
        ],
    );
    command_with_data(
        0xE7,
        &[
            0x32, 0, 0x55, 0, 0x76, 0, 0x66, 0, 0x67, 0, 0x67, 0, 0x87, 0, 0x99, 0, 0xBB, 0, 0x99,
            0, 0x77, 0, 0x44, 0, 0x56, 0, 0x23, 0, 0x33, 0, 0x45, 0,
        ],
    );
    command_with_data(
        0xE8,
        &[
            0, 0, 0x99, 0, 0x87, 0, 0x88, 0, 0x77, 0, 0x66, 0, 0x88, 0, 0xAA, 0, 0xBB, 0, 0x99, 0,
            0x66, 0, 0x55, 0, 0x55, 0, 0x44, 0, 0x44, 0, 0x55, 0,
        ],
    );
    command_with_data(0xE9, &[0xAA, 0, 0, 0]);
    command_with_data(0x00, &[0xAA]);
    command_with_data(0xCF, &[0; 17]);
    command_with_data(0xF0, &[0, 0x50, 0, 0, 0]);
    command_with_data(0xF3, &[0]);
    command_with_data(0xF9, &[0x06, 0x10, 0x29, 0]);
    command_with_data(0x3A, &[0x55]);
    command_with_data(0x11, &[]);
    delay_ms(120);
    command_with_data(0x29, &[]);
    command_with_data(0x35, &[0]);
    command_with_data(0x51, &[0xFF]);
    command_with_data(0x53, &[0x2C]);
    command_with_data(0x55, &[0x82]);
}

fn delay_ms(milliseconds: u32) {
    cortex_m::asm::delay(72_000 * milliseconds);
}

/// 绘制不会随触摸改变的脸部背景。
pub fn draw_face(lcd: &mut Lcd) {
    // 背景先用较亮的青色，方便一眼确认 LCD 已经开始运行新固件。
    lcd.clear(0x867D);

    // 脸部由基本图元组成，不需要手工填写每一个像素。
    draw::fill_circle(lcd, 160, 240, 96, draw::YELLOW);

    // 开机时先显示中性表情。
    draw_expression(lcd, false);
}

/// 只重绘眼睛和嘴巴所在区域。
///
/// `happy = false` 显示中性脸，`happy = true` 显示笑脸。
pub fn draw_expression(lcd: &mut Lcd, happy: bool) {
    // 这一版刻意使用连续写入的矩形图元，不经过逐像素 set_window。
    // 这样按压后的变化足够快、足够明显，便于验证事件和 LCD 更新链路。
    lcd.fill_rect(
        105,
        195,
        110,
        125,
        if happy { 0x07E0 } else { draw::YELLOW },
    );

    if happy {
        // 笑眼和上扬嘴角：全部是快速的连续矩形写入。
        lcd.fill_rect(112, 210, 28, 6, draw::BLACK);
        lcd.fill_rect(180, 210, 28, 6, draw::BLACK);
        lcd.fill_rect(120, 276, 8, 12, draw::RED);
        lcd.fill_rect(128, 286, 12, 8, draw::RED);
        lcd.fill_rect(140, 294, 40, 8, draw::RED);
        lcd.fill_rect(180, 286, 12, 8, draw::RED);
        lcd.fill_rect(192, 276, 8, 12, draw::RED);
    } else {
        // 中性表情也改成快速图元，保证按下和松开都不会阻塞采样。
        lcd.fill_rect(116, 206, 18, 20, draw::BLACK);
        lcd.fill_rect(186, 206, 18, 20, draw::BLACK);
        lcd.fill_rect(125, 282, 70, 7, draw::RED);
    }
}
