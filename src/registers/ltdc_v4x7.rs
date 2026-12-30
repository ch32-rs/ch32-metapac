use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[
        Block {
            name: "Ltdc",
            extends: None,
            description: Some(
                "LCD-TFT Controller.",
            ),
            items: &[
                BlockItem {
                    name: "sscr",
                    description: Some(
                        "Synchronization Size Configuration Register.",
                    ),
                    array: None,
                    byte_offset: 0x0,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Sscr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "bpcr",
                    description: Some(
                        "Back Porch Configuration Register.",
                    ),
                    array: None,
                    byte_offset: 0x4,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Bpcr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "awcr",
                    description: Some(
                        "Active Width Configuration Register.",
                    ),
                    array: None,
                    byte_offset: 0x8,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Awcr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "twcr",
                    description: Some(
                        "Total Width Configuration Register.",
                    ),
                    array: None,
                    byte_offset: 0xc,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Twcr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "gcr",
                    description: Some(
                        "Global Control Register.",
                    ),
                    array: None,
                    byte_offset: 0x10,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Gcr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "srcr",
                    description: Some(
                        "Shadow Reload Configuration Register.",
                    ),
                    array: None,
                    byte_offset: 0x14,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Srcr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "bccr",
                    description: Some(
                        "Background Color Configuration Register.",
                    ),
                    array: None,
                    byte_offset: 0x18,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Bccr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "ier",
                    description: Some(
                        "Interrupt Enable Register.",
                    ),
                    array: None,
                    byte_offset: 0x1c,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Ier",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "isr",
                    description: Some(
                        "Interrupt Status Register.",
                    ),
                    array: None,
                    byte_offset: 0x20,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::Read,
                            bit_size: 32,
                            fieldset: Some(
                                "Isr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "icr",
                    description: Some(
                        "Interrupt Clear Register.",
                    ),
                    array: None,
                    byte_offset: 0x24,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::Write,
                            bit_size: 32,
                            fieldset: Some(
                                "Icr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "lipcr",
                    description: Some(
                        "Line Interrupt Position Configuration Register.",
                    ),
                    array: None,
                    byte_offset: 0x28,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Lipcr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "cpsr",
                    description: Some(
                        "Current Position Status Register.",
                    ),
                    array: None,
                    byte_offset: 0x2c,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Cpsr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "cdsr",
                    description: Some(
                        "Current Display Status Register.",
                    ),
                    array: None,
                    byte_offset: 0x30,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::Read,
                            bit_size: 32,
                            fieldset: Some(
                                "Cdsr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "l1cr",
                    description: Some(
                        "Layerx Control Register.",
                    ),
                    array: None,
                    byte_offset: 0x34,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "L1cr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "lwhpcr",
                    description: Some(
                        "Layerx Window Horizontal Position Configuration Register.",
                    ),
                    array: None,
                    byte_offset: 0x38,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Lwhpcr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "lwvpcr",
                    description: Some(
                        "Layerx Window Vertical Position Configuration Register.",
                    ),
                    array: None,
                    byte_offset: 0x3c,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Lwvpcr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "lckcr",
                    description: Some(
                        "Layerx Color Keying Configuration Register.",
                    ),
                    array: None,
                    byte_offset: 0x40,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Lckcr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "lpfcr",
                    description: Some(
                        "Layerx Pixel Format Configuration Register.",
                    ),
                    array: None,
                    byte_offset: 0x44,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Lpfcr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "ldccr",
                    description: Some(
                        "Layerx Default Color Configuration Register.",
                    ),
                    array: None,
                    byte_offset: 0x4c,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Ldccr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "lcfbar",
                    description: Some(
                        "Layerx Color Frame Buffer Address Register.",
                    ),
                    array: None,
                    byte_offset: 0x54,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Lcfbar",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "lcfblr",
                    description: Some(
                        "Layerx Color Frame Buffer Length Register.",
                    ),
                    array: None,
                    byte_offset: 0x58,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Lcfblr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "lcfblnr",
                    description: Some(
                        "Layerx ColorFrame Buffer Line Number Register.",
                    ),
                    array: None,
                    byte_offset: 0x5c,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::ReadWrite,
                            bit_size: 32,
                            fieldset: Some(
                                "Lcfblnr",
                            ),
                        },
                    ),
                },
                BlockItem {
                    name: "lclutwr",
                    description: Some(
                        "Layerx CLUT Write Register.",
                    ),
                    array: None,
                    byte_offset: 0x60,
                    inner: BlockItemInner::Register(
                        Register {
                            access: Access::Write,
                            bit_size: 32,
                            fieldset: Some(
                                "Lclutwr",
                            ),
                        },
                    ),
                },
            ],
        },
    ],
    fieldsets: &[
        FieldSet {
            name: "Awcr",
            extends: None,
            description: Some(
                "Active Width Configuration Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "aah",
                    description: Some(
                        "Accumulated Active Height (in units of horizontal scan line).",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 11,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "aaw",
                    description: Some(
                        "Accumulated Active Width (in units of pixel clock period).",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 16,
                        },
                    ),
                    bit_size: 12,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Bccr",
            extends: None,
            description: Some(
                "Background Color Configuration Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "bcblue",
                    description: Some(
                        "Background Color Blue value.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "bcgreen",
                    description: Some(
                        "Background Color Green value.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 8,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "bcred",
                    description: Some(
                        "Background Color Red value.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 16,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Bpcr",
            extends: None,
            description: Some(
                "Back Porch Configuration Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "avbp",
                    description: Some(
                        "Accumulated Vertical back porch (in units of horizontal scan line).",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 11,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ahbp",
                    description: Some(
                        "Accumulated Horizontal back porch (in units of pixel clock period).",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 16,
                        },
                    ),
                    bit_size: 12,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cdsr",
            extends: None,
            description: Some(
                "Current Display Status Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "vdes",
                    description: Some(
                        "Vertical Data Enable display Status.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "hdes",
                    description: Some(
                        "Horizontal Data Enable display Status.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 1,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "vsyncs",
                    description: Some(
                        "Vertical Synchronization display Status.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 2,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "hsyncs",
                    description: Some(
                        "Horizontal Synchronization display Status.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 3,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cpsr",
            extends: None,
            description: Some(
                "Current Position Status Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "cypos",
                    description: Some(
                        "Current Y Position.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 16,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cxpos",
                    description: Some(
                        "Current X Position.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 16,
                        },
                    ),
                    bit_size: 16,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Gcr",
            extends: None,
            description: Some(
                "Global Control Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "ltdcen",
                    description: Some(
                        "LCD-TFT controller enable bit.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pcpol",
                    description: Some(
                        "Pixel Clock Polarity.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 28,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "depol",
                    description: Some(
                        "Data Enable Polarity.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 29,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "vspol",
                    description: Some(
                        "Vertical Synchronization Polarity.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 30,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "hspol",
                    description: Some(
                        "Horizontal Synchronization Polarity.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 31,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Icr",
            extends: None,
            description: Some(
                "Interrupt Clear Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "clif",
                    description: Some(
                        "Clears the Line Interrupt Flag.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cfuif",
                    description: Some(
                        "Clears the FIFO Underrun Interrupt flag.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 1,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "crrif",
                    description: Some(
                        "Clears Register Reload Interrupt Flag.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 3,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Ier",
            extends: None,
            description: Some(
                "Interrupt Enable Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "lie",
                    description: Some(
                        "Line Interrupt Enable.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "fuie",
                    description: Some(
                        "FIFO Underrun Interrupt Enable.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 1,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dma_disable",
                    description: Some(
                        "Disable DMA, reload the fetch address from CFBADD and clear the FIFO. Available when the fifth digit from the end of the lot number is greater than zero.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 2,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "rrie",
                    description: Some(
                        "Register Reload interrupt enable.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 3,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Isr",
            extends: None,
            description: Some(
                "Interrupt Status Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "lif",
                    description: Some(
                        "Line Interrupt flag.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "fuif",
                    description: Some(
                        "FIFO Underrun Interrupt flag.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 1,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "rrif",
                    description: Some(
                        "Register Reload Interrupt Flag.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 3,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "L1cr",
            extends: None,
            description: Some(
                "Layerx Control Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "len",
                    description: Some(
                        "Layer Enable.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "colken",
                    description: Some(
                        "Color Keying Enable.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 1,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cluten",
                    description: Some(
                        "Color Look-Up Table Enable.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 4,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Lcfbar",
            extends: None,
            description: Some(
                "Layerx Color Frame Buffer Address Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "cfbadd",
                    description: Some(
                        "Color Frame Buffer Start Address.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 32,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Lcfblnr",
            extends: None,
            description: Some(
                "Layerx ColorFrame Buffer Line Number Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "cfblnbr",
                    description: Some(
                        "Frame Buffer Line Number.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 11,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Lcfblr",
            extends: None,
            description: Some(
                "Layerx Color Frame Buffer Length Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "cfbll",
                    description: Some(
                        "Color Frame Buffer Line Length.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 13,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cfbp",
                    description: Some(
                        "Color Frame Buffer Pitch in bytes.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 16,
                        },
                    ),
                    bit_size: 13,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Lckcr",
            extends: None,
            description: Some(
                "Layerx Color Keying Configuration Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "ckblue",
                    description: Some(
                        "Color Key Blue value.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ckgreen",
                    description: Some(
                        "Color Key Green value.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 8,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ckred",
                    description: Some(
                        "Color Key Red value.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 16,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Lclutwr",
            extends: None,
            description: Some(
                "Layerx CLUT Write Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "blue",
                    description: Some(
                        "Blue value.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "green",
                    description: Some(
                        "Green value.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 8,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "red",
                    description: Some(
                        "Red value.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 16,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "clutadd",
                    description: Some(
                        "CLUT Address.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 24,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Ldccr",
            extends: None,
            description: Some(
                "Layerx Default Color Configuration Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "dcblue",
                    description: Some(
                        "Default Color Blue.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dcgreen",
                    description: Some(
                        "Default Color Green.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 8,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dcred",
                    description: Some(
                        "Default Color Red.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 16,
                        },
                    ),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Lipcr",
            extends: None,
            description: Some(
                "Line Interrupt Position Configuration Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "lipos",
                    description: Some(
                        "Line Interrupt Position.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 11,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Lpfcr",
            extends: None,
            description: Some(
                "Layerx Pixel Format Configuration Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pf",
                    description: Some(
                        "Pixel Format.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 3,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Lwhpcr",
            extends: None,
            description: Some(
                "Layerx Window Horizontal Position Configuration Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "whstpos",
                    description: Some(
                        "Window Horizontal Start Position.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 12,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "whsppos",
                    description: Some(
                        "Window Horizontal Stop Position.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 16,
                        },
                    ),
                    bit_size: 12,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Lwvpcr",
            extends: None,
            description: Some(
                "Layerx Window Vertical Position Configuration Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "wvstpos",
                    description: Some(
                        "Window Vertical Start Position.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 11,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "wvsppos",
                    description: Some(
                        "Window Vertical Stop Position.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 16,
                        },
                    ),
                    bit_size: 11,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Srcr",
            extends: None,
            description: Some(
                "Shadow Reload Configuration Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "imr",
                    description: Some(
                        "Immediate Reload.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "vbr",
                    description: Some(
                        "Vertical Blanking Reload.",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 1,
                        },
                    ),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Sscr",
            extends: None,
            description: Some(
                "Synchronization Size Configuration Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "vsh",
                    description: Some(
                        "Vertical Synchronization Height (in units of horizontal scan line).",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 11,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "hsw",
                    description: Some(
                        "Horizontal Synchronization Width (in units of pixel clock period).",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 16,
                        },
                    ),
                    bit_size: 12,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Twcr",
            extends: None,
            description: Some(
                "Total Width Configuration Register.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "totalh",
                    description: Some(
                        "Total Height (in units of horizontal scan line).",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 0,
                        },
                    ),
                    bit_size: 11,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "totalw",
                    description: Some(
                        "Total Width (in units of pixel clock period).",
                    ),
                    bit_offset: BitOffset::Regular(
                        RegularBitOffset {
                            offset: 16,
                        },
                    ),
                    bit_size: 12,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[],
};
