pub mod ir {
    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct IR {
        pub blocks: &'static [Block],
        pub fieldsets: &'static [FieldSet],
        pub enums: &'static [Enum],
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct Block {
        pub name: &'static str,
        pub extends: Option<&'static str>,

        pub description: Option<&'static str>,
        pub items: &'static [BlockItem],
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct BlockItem {
        pub name: &'static str,
        pub description: Option<&'static str>,

        pub array: Option<Array>,
        pub byte_offset: u32,

        pub inner: BlockItemInner,
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub enum BlockItemInner {
        Block(BlockItemBlock),
        Register(Register),
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct Register {
        pub access: Access,
        pub bit_size: u32,
        pub fieldset: Option<&'static str>,
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct BlockItemBlock {
        pub block: &'static str,
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub enum Access {
        ReadWrite,
        Read,
        Write,
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct FieldSet {
        pub name: &'static str,
        pub extends: Option<&'static str>,

        pub description: Option<&'static str>,
        pub bit_size: u32,
        pub fields: &'static [Field],
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct Field {
        pub name: &'static str,
        pub description: Option<&'static str>,

        pub bit_offset: BitOffset,
        pub bit_size: u32,
        pub array: Option<Array>,
        pub enumm: Option<&'static str>,
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub enum Array {
        Regular(RegularArray),
        Cursed(CursedArray),
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct RegularArray {
        pub len: u32,
        pub stride: u32,
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct CursedArray {
        pub offsets: &'static [u32],
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub enum BitOffset {
        Regular(RegularBitOffset),
        Cursed(CursedBitOffset),
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct RegularBitOffset {
        pub offset: u32,
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct CursedBitOffset {
        pub ranges: &'static [core::ops::RangeInclusive<u32>],
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct Enum {
        pub name: &'static str,
        pub description: Option<&'static str>,
        pub bit_size: u32,
        pub variants: &'static [EnumVariant],
    }

    #[derive(Debug, Eq, PartialEq, Clone)]
    pub struct EnumVariant {
        pub name: &'static str,
        pub description: Option<&'static str>,
        pub value: u64,
    }
}

pub use crate::mem_layout::{Access, MemoryRegion, MemoryRegionKind, MemoryRole, Mode};

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Metadata {
    pub name: &'static str,
    pub family: &'static str,
    pub line: &'static str,
    pub memory: &'static [MemoryRegion],
    pub nv_structs: &'static [NvStructBinding],
    pub memory_options: &'static [MemoryOption],
    pub default_memory_option: &'static str,
    pub peripherals: &'static [Peripheral],
    // pub nvic_priority_bits: Option<u8>,
    pub interrupts: &'static [Interrupt],
    pub dma_channels: &'static [DmaChannel],
}

/// Binds `NvStruct` descriptors to a memory region by name. Split from
/// `MemoryRegion` so the always-available `mem_layout` module stays free of
/// `&'static ir::IR` references.
#[derive(Debug, Eq, PartialEq, Clone)]
pub struct NvStructBinding {
    pub region: &'static str,
    pub structs: &'static [NvStruct],
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct MemoryOption {
    pub name: &'static str,
    pub region_sizes: &'static [(&'static str, u32)],
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct NvStruct {
    pub name: &'static str,
    pub offset: u32,
    pub kind: &'static str,
    pub version: &'static str,
    pub block: &'static str,
    pub defaults: &'static [(&'static str, u32)],
    pub ir: &'static ir::IR,
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Interrupt {
    pub name: &'static str,
    pub number: u32,
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Package {
    pub name: &'static str,
    pub package: &'static str,
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Peripheral {
    pub name: &'static str,
    pub address: u64,
    pub registers: Option<PeripheralRegisters>,
    pub rcc: Option<PeripheralRcc>,
    pub remap: Option<PeripheralRemapRegister>,
    pub pins: &'static [PeripheralPin],
    pub dma_channels: &'static [PeripheralDmaChannel],
    pub interrupts: &'static [PeripheralInterrupt],
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct PeripheralRegisters {
    pub kind: &'static str,
    pub version: &'static str,
    pub block: &'static str,
    pub ir: &'static ir::IR,
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct PeripheralInterrupt {
    pub signal: &'static str,
    pub interrupt: &'static str,
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct PeripheralRcc {
    pub bus_clock: &'static str,
    pub kernel_clock: PeripheralRccKernelClock,
    pub enable: Option<PeripheralRccRegister>,
    pub reset: Option<PeripheralRccRegister>,
    pub stop_mode: StopMode,
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct PeripheralRccRegister {
    pub register: &'static str,
    pub field: &'static str,
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct PeripheralRemapRegister {
    pub register: &'static str,
    pub field: &'static str,
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub enum PeripheralRccKernelClock {
    Clock(&'static str),
    Mux(PeripheralRccRegister),
}

#[derive(Debug, Eq, PartialEq, Clone, Default)]
pub enum StopMode {
    #[default]
    Stop1, // Peripheral prevents chip from entering Stop1
    Stop2,   // Peripheral prevents chip from entering Stop2
    Standby, // Peripheral does not prevent chip from entering Stop
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct PeripheralPin {
    pub pin: &'static str,
    pub signal: &'static str,
    /// Central PCFR remap group (V0/V1/V2/V3/X0/L1/641/643). Mutually exclusive with `af`.
    pub remap: Option<u8>,
    /// Per-pin AF number for AFR-style mux (CH32H4). Mutually exclusive with `remap`.
    pub af: Option<u8>,
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct DmaChannel {
    pub name: &'static str,
    pub dma: &'static str,
    pub channel: u32,
    pub dmamux: Option<&'static str>,
    pub dmamux_channel: Option<u32>,
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct PeripheralDmaChannel {
    pub signal: &'static str,
    pub channel: Option<&'static str>,
    pub dmamux: Option<&'static str>,
    pub dma: Option<&'static str>,
    pub request: Option<u32>,
}
/// All chip/core identifiers included in this generated PAC, sorted and deduplicated.
pub const ALL_CHIPS: &[&str] = &[
    "CH32F103C6T6",
    "CH32F103C8T6",
    "CH32F103C8U6",
    "CH32F103R8T6",
    "CH32F203C6T6",
    "CH32F203C8T6",
    "CH32F203C8U6",
    "CH32F203CBT6",
    "CH32F203K8T6",
    "CH32F203RBT6",
    "CH32F203RCT6",
    "CH32F203VCT6",
    "CH32F205RBT6",
    "CH32F207VCT6",
    "CH32F208RBT6",
    "CH32F208WBU6",
    "CH32H415REU6-qingke-v3f",
    "CH32H415REU6-qingke-v5f",
    "CH32H416RDU6-qingke-v3f",
    "CH32H416RDU6-qingke-v5f",
    "CH32H417MEU6-qingke-v3f",
    "CH32H417MEU6-qingke-v5f",
    "CH32H417QEU6-qingke-v3f",
    "CH32H417QEU6-qingke-v5f",
    "CH32H417WEU6-qingke-v3f",
    "CH32H417WEU6-qingke-v5f",
    "CH32L103C8T6",
    "CH32L103F7P6",
    "CH32L103F8P6",
    "CH32L103F8U6",
    "CH32L103G8R6",
    "CH32L103K8U6",
    "CH32M007x8x6",
    "CH32M030C8T7",
    "CH32M030C8U3",
    "CH32M030C8U7",
    "CH32M030C9U7",
    "CH32M030G8R7",
    "CH32M030K8U7",
    "CH32M103G8R6",
    "CH32V002x4x6",
    "CH32V003A4M6",
    "CH32V003F4P6",
    "CH32V003F4U6",
    "CH32V003J4M6",
    "CH32V003x4x6",
    "CH32V004x6x1",
    "CH32V005x6x6",
    "CH32V006F4U6",
    "CH32V006x8x6",
    "CH32V007x8x6",
    "CH32V103C6T6",
    "CH32V103C8T6",
    "CH32V103C8U6",
    "CH32V103R8T6",
    "CH32V203C6T6",
    "CH32V203C8T6",
    "CH32V203C8U6",
    "CH32V203F6P6",
    "CH32V203F8P6",
    "CH32V203F8U6",
    "CH32V203G6U6",
    "CH32V203G8R6",
    "CH32V203K6T6",
    "CH32V203K8T6",
    "CH32V203RBT6",
    "CH32V205CCT6",
    "CH32V205RCT6",
    "CH32V205VCT6",
    "CH32V208CBU6",
    "CH32V208GBU6",
    "CH32V208RBT6",
    "CH32V208WBU6",
    "CH32V303CBT6",
    "CH32V303RBT6",
    "CH32V303RCT6",
    "CH32V303VCT6",
    "CH32V305FBP6",
    "CH32V305GBU6",
    "CH32V305RBT6",
    "CH32V307RCT6",
    "CH32V307VCT6",
    "CH32V307WCU6",
    "CH32V317VCT6",
    "CH32V317WCU6",
    "CH32V407RET6",
    "CH32V407VET6",
    "CH32V407WEU6",
    "CH32V467RET6",
    "CH32V467VET6",
    "CH32V467WEU6",
    "CH32X033F8P6",
    "CH32X034F8P6",
    "CH32X034F8U6",
    "CH32X035C8T6",
    "CH32X035F7P6",
    "CH32X035F8U6",
    "CH32X035G8R6",
    "CH32X035G8U6",
    "CH32X035R8T6",
    "CH32X305RCT6",
    "CH32X315CCU6",
    "CH32X315MCU6",
    "CH32X315WCU6",
    "CH641",
    "CH643",
];
/// All peripheral instances with registers, across the generated chips.
pub const ALL_PERIPHERAL_NAMES: &[&str] = &[
    "ADC",
    "ADC1",
    "ADC2",
    "ADC3",
    "ADC4",
    "AFIO",
    "ARGB",
    "AWU",
    "BKP",
    "BLE_AES",
    "BLE_BB",
    "BLE_LLE",
    "BLE_RFEND",
    "CAN1",
    "CAN2",
    "CAN3",
    "CRC",
    "DAC",
    "DAC1",
    "DFSDM",
    "DMA1",
    "DMA2",
    "DMAMUX",
    "DVP",
    "ESIG",
    "ETH",
    "EXTEN",
    "EXTEND",
    "EXTI",
    "FLASH",
    "FSMC",
    "GPIOA",
    "GPIOB",
    "GPIOC",
    "GPIOD",
    "GPIOE",
    "GPIOF",
    "HSADC",
    "HSEM",
    "I2C",
    "I2C1",
    "I2C2",
    "I2C3",
    "I2C4",
    "I3C",
    "IPC",
    "IWDG",
    "LPTIM1",
    "LPTIM2",
    "LTDC",
    "OPA",
    "OTG_FS",
    "PFIC",
    "PIOC",
    "PSRAM",
    "PWR",
    "QSPI1",
    "RCC",
    "RNG",
    "RTC",
    "SDIO",
    "SPI1",
    "SPI2",
    "SPI3",
    "SPI4",
    "SYSTICK",
    "TIM1",
    "TIM10",
    "TIM11",
    "TIM12",
    "TIM2",
    "TIM3",
    "TIM4",
    "TIM5",
    "TIM6",
    "TIM7",
    "TIM8",
    "TIM9",
    "UART1",
    "USART1",
    "USART10",
    "USART2",
    "USART3",
    "USART4",
    "USART5",
    "USART6",
    "USART7",
    "USART8",
    "USART9",
    "USBD",
    "USBFS",
    "USBHS",
    "USBHS1",
    "USBHS2",
    "USBPD",
    "USBPD0",
    "USBPD1",
    "USBRAM",
    "USBSS",
    "WWDG",
];
/// All peripheral kinds and their versions, across the generated chips.
pub const ALL_PERIPHERAL_VERSIONS: &[(&str, &[&str])] = &[
    (
        "adc",
        &[
            "ch641", "f2", "h4", "l1", "m030", "v003", "v00x", "v1", "v1_f1", "v205", "v3", "v4x7",
            "x0", "x315",
        ],
    ),
    (
        "afio",
        &[
            "ch641", "h4", "l1", "m030", "v003", "v00x", "v205", "v3", "v4x7", "x0", "x315",
        ],
    ),
    ("argb", &["v4x7", "x315"]),
    ("awu", &["x0"]),
    ("bkp", &["v3", "v3_d6", "v4x7"]),
    ("bleaes", &["v208"]),
    ("blebb", &["v208"]),
    ("blelle", &["v208"]),
    ("blerfend", &["v208"]),
    ("can", &["h4", "l1", "v205", "v3", "v4x7"]),
    ("crc", &["h4"]),
    ("dac", &["h4", "v3"]),
    ("dfsdm", &["h4"]),
    ("dma", &["h4", "m030", "v1", "v205", "v4x7", "x315"]),
    ("dmamux", &["h4"]),
    ("dvp", &["v3"]),
    ("emac", &["h4", "v1", "v4x7"]),
    ("esig", &["h4"]),
    ("eth", &["10m"]),
    ("exten", &["v00x"]),
    (
        "extend",
        &[
            "ch641", "f2", "f2_d8w", "l1", "m030", "v0", "v1", "v205", "v3", "v4x7", "x315",
        ],
    ),
    ("exti", &["common", "v4x7"]),
    (
        "flash",
        &[
            "h4", "l1", "m030", "v0", "v00x", "v1", "v205", "v3", "v4x7", "x0", "x315",
        ],
    ),
    ("fsmc", &["v4x7"]),
    ("gpio", &["h4", "v0", "v3", "x0"]),
    ("hsadc", &["h4"]),
    ("hsem", &["h4"]),
    ("i2c", &["v0", "v3"]),
    ("i3c", &["v4x7"]),
    ("ipc", &["h4"]),
    ("iwdg", &["h4", "v00x"]),
    ("lptim", &["l1"]),
    ("ltdc", &["v4x7"]),
    ("opa", &["h4", "l1", "m030", "v00x", "v205", "v3", "x0"]),
    ("otg", &["v2"]),
    ("pfic", &["h4", "m030", "rv2", "rv3", "rv4", "v205", "v4x7"]),
    ("pioc", &["v205", "x0"]),
    ("psram", &["v4x7"]),
    ("pwr", &["h4", "m030", "v00x", "v3", "v4x7", "x315"]),
    ("qspi", &["v205"]),
    (
        "rcc",
        &[
            "ch641", "h4", "l1", "m030", "v003", "v00x", "v1", "v205", "v3", "v3_d8c", "v4x7",
            "x0", "x315",
        ],
    ),
    ("rng", &["v3"]),
    ("rtc", &["common"]),
    ("sdio", &["v3", "v4x7"]),
    ("sltm", &["v00x"]),
    ("spi", &["h4", "m030", "v0", "v3", "v4x7"]),
    ("systick", &["rv2", "rv3", "rv4", "v3f_v5f", "v4x7"]),
    ("timer", &["h4", "m030", "v3", "v3b", "v4x7", "x0", "x315"]),
    ("usart", &["common", "h4", "v4x7"]),
    ("usb", &["l1fs", "v1fs", "v2fs", "x0fs"]),
    ("usbd", &["v2"]),
    ("usbfs", &["h4"]),
    ("usbhs", &["h4", "v3", "v4x7", "x315"]),
    ("usbpd", &["ch641", "h4", "l1", "m030", "x0", "x315"]),
    ("usbram", &["16x1_512"]),
    ("usbss", &["h4", "x315"]),
    ("wwdg", &["common", "v00x"]),
];
