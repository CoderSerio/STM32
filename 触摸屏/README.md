# 触摸屏与 LCD

这个子项目用于学习精英 STM32F103 V2 开发板所搭配的 `ATK-MD0350` TFTLCD 模块。目前已经跑通两条彼此独立的链路：

```text
XPT2046 电阻触摸 → STM32 读取按压和原始坐标 → 控制 LED0
NT35310 LCD       → FSMC 16 位总线          → 绘制 RGB565 图形
```

> 模块使用的是 XPT2046 电阻式触摸屏，不是电容屏。手指按压也能使用，但它检测的是屏幕受到的压力；后续若要得到准确屏幕坐标，还需要做校准。

## 如何运行

先连接 ST-Link，然后在本目录执行：

```bash
cargo check
cargo flash --chip STM32F103ZE --release
```

这里推荐 `cargo flash`：它烧录完就会退出并释放 ST-Link。`cargo run --release` 会按照 `.cargo/config.toml` 中的 runner 启动 `probe-rs run`，调试会话会继续占用 ST-Link，需要按 `Ctrl-C` 才能再次烧录。

烧录成功后，LCD 默认显示一个中性表情；按住触摸屏时，它会变成笑脸，同时板载 LED0 点亮；松开后恢复中性表情。

## 项目结构

```text
src/
├── main.rs  # 时钟、GPIO、FSMC 和触摸屏初始化，以及应用主循环
├── lcd.rs   # NT35310 初始化、显存窗口和 LCD 写入
└── draw.rs  # 与 LCD 型号无关的圆、矩形和 RGB565 位图算法
```

这种划分刻意把三件事分开：

- `main.rs` 决定程序要做什么；
- `lcd.rs` 解决像素怎样到达这块屏幕；
- `draw.rs` 解决要画什么图形。

以后可以继续增加 `assets.rs` 保存 Emoji、图标或照片转换出的 RGB565 位图。

## 关键引脚

### XPT2046 电阻触摸

| 功能 | STM32 引脚 |
| --- | --- |
| T_CLK | PB1 |
| T_MOSI | PF9 |
| T_MISO | PB2 |
| T_PEN | PF10 |
| T_CS | PF11 |

当前驱动按厂家例程使用 GPIO 软件模拟 SPI。`T_PEN` 为低电平时表示屏幕被按下，再通过 `0xD0` 和 `0x90` 命令读取 12 位 X/Y ADC 原始值。

### NT35310 LCD

LCD 使用 FSMC 的 16 位 8080 总线：

| 功能 | STM32 引脚/资源 |
| --- | --- |
| CS | PG12 / FSMC_NE4 |
| RS/DC | PG0 / FSMC_A10 |
| WR | PD5 / FSMC_NWE |
| RD | PD4 / FSMC_NOE |
| 背光 | PB0 |
| 数据总线 | FSMC D0-D15，分布于 GPIOD 和 GPIOE |

在 16 位总线中，A10 对应的字节地址偏移为 `2^10 × 2 = 0x800`，因此：

```text
命令地址：0x6C00_07FE
数据地址：0x6C00_0800
```

## 一次重要的排错

最初 LCD 始终黑屏，但触摸仍然正常。根因并不是屏幕损坏，而是 FSMC 寄存器索引写错：

```rust
fsmc.bcr(3) // 错误：bcr(n) 的 n=0 对应 BCR2，因此 3 已越界
```

程序在进入真正的 LCD 初始化前就停在 `panic-halt`。改用具名寄存器后恢复正常：

```rust
fsmc.bcr4()
fsmc.btr4()
fsmc.bwtr4()
```

这也说明嵌入式程序“没有画面”不一定代表屏幕或绘图命令有问题；程序可能更早就停止了。调试时应逐层验证时钟、GPIO、外设寄存器、总线通信，最后才是图形算法。

## 参考资料

- [NT35310 数据手册](../参考资料/NT35310数据手册.pdf)
- [开发板硬件参考手册](../参考资料/硬件参考手册.pdf)
- [STM32F103 开发指南](../参考资料/开发指南（新人不知道做什么可以看看）.pdf)
- 厂家资料包中的 `实验26 触摸屏实验/Drivers/BSP/TOUCH`
- 厂家资料包中的 `实验13 TFTLCD MCU屏实验/Drivers/BSP/LCD`

NT35310 手册确认了屏幕为 `320 × 480`、支持 16 位 8080 MPU 接口，并使用 `2Ah / 2Bh / 2Ch` 命令设置窗口和写入显存。厂家例程则提供了本模块实际使用的 GPIO、FSMC 时序和上电初始化寄存器表。
