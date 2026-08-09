# STM32F103ZET6 Rust

这是一个面向自己的 STM32 Rust 入门练习项目的合集。

## 项目结构

本项目下的子项目都符合这个文件结构：

```text
project/
├── .cargo/config.toml  # ARM 编译目标、cargo run 使用的烧录器写在这里
├── Cargo.toml          
├── memory.x            # STM32 的 Flash / SRAM 内存布局
└── src/main.rs         
```

当前实验：

- `闪烁灯`：第一份最小固件，熟悉编译、烧录、GPIO 和定时器。
- `控制灯`：练习多个 LED、按键与流水灯控制。
- [`触摸屏`](./触摸屏/)：XPT2046 电阻触摸、NT35310 LCD、FSMC 和基本图形绘制。

## 开发前置准备

### 硬件层面

- MCU：`STM32F103ZET6`，Cortex-M3，512 KB Flash，64 KB SRAM
- 下载器：ST-Link V2
- 主机：macOS（mac 其实比 windows，毕竟是 unix liked）


### 软件方面

这里用 Rust 进行开发——没有别的理由，就单纯是想着么做。
Rust 和 Cargo 已安装后，为 Cortex-M3 安装交叉编译目标，并安装烧录工具：

```bash
# 安装交叉编译工具，支持把 rust 编译成 stm32 平台能跑的产物
rustup target add thumbv7m-none-eabi
# 调试工具，具体用法看下方示范
cargo install probe-rs-tools --locked
```

确认 Mac 看见 ST-Link：

```bash
probe-rs list
```

预期会出现类似输出：

```text
[0]: STLink V2 -- ... (ST-LINK)
```

若要在不写入任何程序的前提下测试调试链路，可指定已知芯片型号：

```bash
probe-rs attach --chip STM32F103ZE
```

这个命令会一直保持调试连接，按 `Ctrl-C` 退出即可。它的成功表示以下链路通了：

```text
Mac → USB → ST-Link → JTAG/SWD → STM32F103ZE
```

## 编译与烧录

还是以 闪烁灯 那个项目为例子，
先只检查能否编译，不触碰开发板：

```bash
cargo check
```


最后执行第一次烧录：

> 这里的产物，叫做固件（firmware），虽然这个名字很迷，但确实就是指运行在硬件设备内部的程序
> --release 就是打生产包，有编译优化，这也是cargo自带的一套机制

```bash
cargo run --release
```

最后一条命令之所以能烧录，是因为 `.cargo/config.toml` 配置了一个脚本：

> cargo 不能像是 npm 那样配置脚本，cargo run 对应的就是 runner（说实话我觉得很烂）

```toml
runner = "probe-rs run --chip STM32F103ZE"
```

成功后，板载红色 `LED0` 应大约每秒改变一次状态，一切流程就走通了。

## 参考资料

- [本项目的硬件参考手册](./参考资料/硬件参考手册.pdf)
- [本硬件的开发指南（新人不知道做点什么的话可以看看）](./参考资料/开发指南（新人不知道做什么可以看看）.pdf)
- [NT35310 LCD 控制器数据手册](./参考资料/NT35310数据手册.pdf)
- [触摸屏与 LCD 实验说明](./触摸屏/README.md)
- [stm32f1xx-hal](https://docs.rs/stm32f1xx-hal)
- [probe-rs](https://probe.rs/)
- [cortex-m-rt](https://docs.rs/cortex-m-rt)
