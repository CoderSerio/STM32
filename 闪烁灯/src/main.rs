#![no_std]
#![no_main]


// cortex_m 是 arm 的一套 cpu 内核，asm 指的是 assembly 的意思
// use cortex_m::asm;
// rt 的含义是 runtime，运行时，也就是程序运行起来之后，所需要的一些东西，比如调用 #[entry] 标记的函数
use cortex_m_rt::entry;
use panic_halt as _;
use stm32f1xx_hal::{pac, prelude::*, timer::Timer};

#[entry]
fn main() -> ! {
    // cp 拥有 CPU 内核的实例，可以访问内核的一些硬件接口
    // cp.SYST  - SysTick 系统定时器
    // cp.NVIC  - 中断控制器
    // cp.SCB   - 系统控制块
    // cp.DWT   - 调试与性能计数器
    // take() 的意义是：每种硬件资源只能被安全地取得一次。
    let cp = cortex_m::Peripherals::take().unwrap();
    // dp 是 STM32 的实例，可以访问板子本身的一些硬件接口
    // dp.GPIOA  - PA0、PA1、PA2...等引脚
    // dp.GPIOB  - PB0、PB1、PB2...等引脚
    // dp.GPIOC  - PC0、PC1、PC2...等引脚
    // dp.RCC    - 时钟控制器（Reset and Clock Control）
    // dp.FLASH  - 闪存控制器
    // dp.USART1 - 串口1
    // dp.SPI1   - 串行外设接口1
    // dp.TIM1   - 定时器1
    // dp.USB    - 通用串行总线
    let dp = pac::Peripherals::take().unwrap();
     // 开发板 = STM32 芯片 + LED/屏幕/按键/接口等外围电路
    // 而 STM32 芯片 = CPU 内核 + 其他一堆硬件模块
    // GPIOA、GPIOB、RCC、USART1 这一大堆 ABI 都是根据内核模块固定来的，不是用某种协议自动协商/发现的。
    // 大概就是干的这样的事情：
    // cp / dp
    //   ↓
    // 一次性取得硬件资源
    //   ↓
    // 拆分成 RCC、GPIO、SysTick 等资源
    //   ↓
    // 分别交给对应的驱动

    // constrain 包装成 HAL 提供的受约束 API，做一层包装
    // HAL 是 Hardware Abstraction Layer
    let mut rcc = dp.RCC.constrain();
    let mut gpio_a = dp.GPIOA.split(&mut rcc);
    let mut gpio_b = dp.GPIOB.split(&mut rcc);
    let mut gpio_e = dp.GPIOE.split(&mut rcc);

    // 两颗板载 LED 都是低电平点亮。
    // LED0 (red)   -> PB5
    // LED1 (green) -> PE5
    // 这个 api 实际上同时做两件事：
    // 确认模式（说实话不太理解）：它是输入、推挽输出，还是开漏输出？
    // 确认电平：高/低
    let mut led0 = gpio_b.pb5.into_push_pull_output(&mut gpio_b.crl);
    let mut led1 = gpio_e.pe5.into_push_pull_output(&mut gpio_e.crl);
    led0.set_high(); // 初始熄灭
    led1.set_high(); // 初始熄灭

    // 两个普通按键接地，按下时读取到低电平；因此使用内部上拉输入。
    // KEY0 -> PE4, KEY1 -> PE3
    let key0 = gpio_e.pe4.into_pull_up_input(&mut gpio_e.crl);
    let key1 = gpio_e.pe3.into_pull_up_input(&mut gpio_e.crl);

    // WK_UP 的硬件接法与 KEY0/KEY1 相反：按下时为高电平。
    // 它使用内部下拉输入，按下时应判断为 high。
    let key_up = gpio_a.pa0.into_pull_down_input(&mut gpio_a.crl);

    // TPAD 是板载电容触摸区域，连接 PA1。
    // 先保留原始引脚；后续实现电容触摸测量时，会把它切换为对应模式。
    let tpad = gpio_a.pa1;

    // 这里就用到了上面刚学到的知识了，拿cp开个时钟。按 HAL 默认 RCC 所选时钟，
    // 将其配置为 1 Hz 定时器。
    let mut timer = Timer::syst(cp.SYST, &rcc.clocks).counter_hz();
    // 为啥这里的 1 可以有 方法？
    // 这是因为，stm32f1xx-hal 这种库，给 1 建立了一个 trait
    // 1.Hz()   // 每秒1次
    // 1.kHz()  // 一个类型化的 1 kHz 频率值
    // 1.MHz()  // 一个类型化的 1 MHz 频率值
    timer.start(1.Hz()).unwrap();
    // 如果要想更慢怎么办？0.5.Hz() 不行——这就是这个库设计得比较傻逼的地方了
    // 得这么写 ticks += 1; if ticks >= 2 { do sth... }，说实话看笑了  
    let mut tickes = 0;

    loop {
        // nb 是 non-blocking，看成是 async 就行了
        // timer.wait() 单独用的时候不会等待一秒。它马上检查硬件状态，然后立刻返回结果：
        // 如果定时器尚未到点  => Err(WouldBlock)
        // OK了             => Ok(())
        // block 则像是加了一个小的 loop：
        // OK了             => break,
        // Err(还没返回结果) => continue,
        // Err(硬件错误) => panic!("硬件错误"),
        nb::block!(timer.wait()).unwrap();

        tickes += 1;

        if tickes >= 2 {
            // 用翻转电平，避免假定具体的亮/灭电压极性。
            led0.toggle();
            tickes = 0;
        }

        // led0.set_high(); // 输出高电平，LED0 熄灭
        // led0.set_low();  // 输出低电平，LED0 点亮
        // led0.toggle();   // 翻转当前状态
        // led1.set_low();  // 输出低电平，LED1 点亮

        // 你接下来写的“按钮/跑马灯”逻辑会使用：
        // key0、key1、key_up、led0、led1。
        // tpad 暂时只保留，不要把它当成普通按键读取。
        let _ = (&key0, &key1, &key_up, &tpad, &mut led1);

        // 这个，就是走一条 NOP 指令，就是啥也不做，消耗一个 CPU 周期
        // 这一部分代码写下来其实还是不知道有什么用
        // asm::nop();
    }
}
