//! 与具体 LCD 型号无关的绘制算法。
//!
//! 这里不关心像素最终是怎样发送到屏幕的；只要求调用方实现 `Canvas`。
//! 之后 `lcd.rs` 会实现这个 trait，`main.rs` 则负责把触摸事件交给绘制层。

/// LCD 常用的 RGB565 颜色格式。
///
/// 16 位依次存储：5 位红色、6 位绿色、5 位蓝色。
pub type Color = u16;

pub const BLACK: Color = 0x0000;
pub const WHITE: Color = 0xFFFF;
pub const YELLOW: Color = 0xFFE0;
pub const RED: Color = 0xF800;
pub const BLUE: Color = 0x001F;

/// 绘制目标的最小能力。
///
/// LCD、模拟器或未来的离屏缓冲区都可以实现它，因此图形算法不和硬件绑死。
pub trait Canvas {
    fn width(&self) -> u16;
    fn height(&self) -> u16;
    fn set_pixel(&mut self, x: u16, y: u16, color: Color);
}

/// 填充一个矩形；超出屏幕的部分会自动裁掉。
pub fn fill_rect(canvas: &mut impl Canvas, x: u16, y: u16, width: u16, height: u16, color: Color) {
    let right = x.saturating_add(width).min(canvas.width());
    let bottom = y.saturating_add(height).min(canvas.height());

    for py in y..bottom {
        for px in x..right {
            canvas.set_pixel(px, py, color);
        }
    }
}

/// 画一个实心圆。这个版本刻意写得直白，方便以后对照优化版理解。
pub fn fill_circle(
    canvas: &mut impl Canvas,
    center_x: u16,
    center_y: u16,
    radius: u16,
    color: Color,
) {
    let radius_squared = i32::from(radius) * i32::from(radius);

    for y in -(i32::from(radius))..=i32::from(radius) {
        for x in -(i32::from(radius))..=i32::from(radius) {
            if x * x + y * y <= radius_squared {
                let px = i32::from(center_x) + x;
                let py = i32::from(center_y) + y;
                if px >= 0
                    && py >= 0
                    && px < i32::from(canvas.width())
                    && py < i32::from(canvas.height())
                {
                    canvas.set_pixel(px as u16, py as u16, color);
                }
            }
        }
    }
}

/// 绘制 RGB565 位图。
///
/// `pixels` 按“从左到右、从上到下”的顺序排列；长度不足时直接返回，避免越界。
pub fn draw_bitmap_rgb565(
    canvas: &mut impl Canvas,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    pixels: &[Color],
) {
    if pixels.len() < usize::from(width) * usize::from(height) {
        return;
    }

    for row in 0..height {
        for column in 0..width {
            let index = usize::from(row) * usize::from(width) + usize::from(column);
            let px = x.saturating_add(column);
            let py = y.saturating_add(row);
            if px < canvas.width() && py < canvas.height() {
                canvas.set_pixel(px, py, pixels[index]);
            }
        }
    }
}
