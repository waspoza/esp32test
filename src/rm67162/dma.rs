//! On-board RM67162 AMOLED screen driver
use core::iter;
use core::ptr::addr_of;
use defmt::info;

use embedded_graphics::{
    Pixel,
    framebuffer::Framebuffer,
    pixelcolor::{
        Rgb565,
        raw::{BigEndian, RawU16, ToBytes},
    },
    prelude::{DrawTarget, OriginDimensions, Size},
    primitives::Rectangle,
};
use embedded_hal::{delay::DelayNs, digital::OutputPin};

use esp_hal::{
    DriverMode,
    dma::{BurstConfig, DmaDescriptor, DmaTxBuffer, Owner, Preparation, TransferDirection},
    spi::master::{Address, Command, DataMode, SpiDma},
};

use crate::rm67162::Orientation;

pub const SCREEN_SIZE: Size = Size::new(240, 536);

const BUFFER_PIXELS: usize = 16368 / 2;
const BUFFER_SIZE: usize = BUFFER_PIXELS * 2;
static mut DMA_BUFFER: [u8; BUFFER_SIZE] = [0u8; BUFFER_SIZE];

pub struct RM67162Dma<'a, CS, Dm: DriverMode> {
    spi: Option<SpiDma<'a, Dm>>,
    cs: CS,
    orientation: Orientation,
}

impl<CS, Dm> RM67162Dma<'_, CS, Dm>
where
    CS: OutputPin,
    Dm: DriverMode,
{
    pub fn new<'a>(spi: SpiDma<'a, Dm>, cs: CS) -> RM67162Dma<'a, CS, Dm> {
        RM67162Dma {
            spi: Some(spi),
            cs,
            orientation: Orientation::Portrait,
        }
    }

    pub fn set_orientation(&mut self, orientation: Orientation) -> Result<(), ()> {
        self.orientation = orientation;

        self.send_cmd(0x36, &[self.orientation.to_madctr()])
    }

    pub fn reset(&self, rst: &mut impl OutputPin, delay: &mut impl DelayNs) -> Result<(), ()> {
        rst.set_low().unwrap();
        delay.delay_ms(300);

        rst.set_high().unwrap();
        delay.delay_ms(200);
        Ok(())
    }

    fn send_cmd(&mut self, cmd: u32, data: &[u8]) -> Result<(), ()> {
        let txbuf = StaticReadBuffer::new(data.as_ptr(), data.len());
        self.cs.set_low().unwrap();

        let mut spi = self.spi.take().unwrap();
        let tx = spi
            .half_duplex_write(
                DataMode::Single,
                Command::_8Bit(0x02, DataMode::Single),
                Address::_24Bit(cmd << 8, DataMode::Single),
                0,
                txbuf.len,
                txbuf,
            )
            .unwrap();
        (spi, _) = tx.wait();
        self.spi.replace(spi);

        self.cs.set_high().unwrap();
        Ok(())
    }

    // rm67162_qspi_init
    pub fn init(&mut self, delay: &mut impl embedded_hal::delay::DelayNs) -> Result<(), ()> {
        for _ in 0..1 {
            let mut buf = [0x55];
            self.send_cmd(0x11, &buf[..0])?; // sleep out
            delay.delay_ms(120);

            buf[0] = 0x55;
            self.send_cmd(0x3A, &buf)?; // 16bit mode

            buf[0] = 0;
            self.send_cmd(0x51, &buf)?; // write brightness

            self.send_cmd(0x29, &buf[..0])?; // display on
            delay.delay_ms(120);

            buf[0] = 0x30;
            self.send_cmd(0x51, &buf)?; // write brightness

            buf[0] = 0x00;
            self.send_cmd(0x35, &buf)?; // tearing effect line on
            info!("rm67162_qspi_init");
        }

        self.set_orientation(self.orientation)?;
        Ok(())
    }

    pub fn set_address(&mut self, x1: u16, y1: u16, x2: u16, y2: u16) -> Result<(), ()> {
        self.send_cmd(
            0x2a,
            &[(x1 >> 8) as u8, (x1 & 0xFF) as u8, (x2 >> 8) as u8, (x2 & 0xFF) as u8],
        )?;
        self.send_cmd(
            0x2b,
            &[(y1 >> 8) as u8, (y1 & 0xFF) as u8, (y2 >> 8) as u8, (y2 & 0xFF) as u8],
        )?;
        self.send_cmd(0x2c, unsafe { &DMA_BUFFER[..0] })?;
        Ok(())
    }

    fn draw_point(&mut self, x: u16, y: u16, color: Rgb565) -> Result<(), ()> {
        self.set_address(x, y, x, y)?;

        let raw = color.to_be_bytes();
        let txbuf = StaticReadBuffer::new(raw.as_ptr(), 2);

        self.cs.set_low().unwrap();

        let mut spi = self.spi.take().unwrap();
        let tx = spi
            .half_duplex_write(
                DataMode::Quad,
                Command::_8Bit(0x32, DataMode::Single),
                Address::_24Bit(0x2C << 8, DataMode::Single),
                0,
                txbuf.len,
                txbuf,
            )
            .unwrap();
        (spi, _) = tx.wait();
        self.spi.replace(spi);

        self.cs.set_high().unwrap();
        Ok(())
    }

    #[inline]
    fn dma_send_colors(&mut self, txbuf: StaticReadBuffer, first_send: bool) -> Result<(), ()> {
        let mut spi = self.spi.take().unwrap();

        let tx = if first_send {
            spi.half_duplex_write(
                DataMode::Quad,
                Command::_8Bit(0x32, DataMode::Single),
                Address::_24Bit(0x2C << 8, DataMode::Single),
                0,
                txbuf.len,
                txbuf,
            )
            .unwrap()
        } else {
            spi.half_duplex_write(
                DataMode::Quad,
                Command::None,
                Address::None,
                0,
                txbuf.len,
                txbuf,
            )
            .unwrap()
        };
        (spi, _) = tx.wait();
        self.spi.replace(spi);
        Ok(())
    }

    // fill a rectangle with raw color buffer, the buffer must be in 16bit rgb565 format
    pub unsafe fn fill_raw_colors(
        &mut self,
        x: u16,
        y: u16,
        w: u16,
        h: u16,
        raw_colors: &[u8],
    ) -> Result<(), ()> {
        self.set_address(x, y, x + w - 1, y + h - 1)?;

        self.cs.set_low().unwrap();
        let txbuf = StaticReadBuffer::new(raw_colors.as_ptr(), raw_colors.len());
        self.dma_send_colors(txbuf, true)?;
        self.cs.set_high().unwrap();
        Ok(())
    }

    /// Use a framebuffer to fill the screen.
    /* Framebuffer::<
        Rgb565,
        _,
        BigEndian,
        536,
        240,
        { embedded_graphics::framebuffer::buffer_size::<Rgb565>(536, 240) },
    > */
    // pub unsafe fn fill_with_framebuffer(&mut self, raw_framebuffer: &[u8]) -> Result<(), ()> {
    //     self.set_address(
    //         0,
    //         0,
    //         self.size().width as u16 - 1,
    //         self.size().height as u16 - 1,
    //     )?;

    //     let mut first_send = true;
    //     self.cs.set_low().unwrap();

    //     for chunk in raw_framebuffer.chunks(BUFFER_SIZE) {
    //         let txbuf = StaticReadBuffer::new(chunk.as_ptr(), chunk.len());
    //         self.dma_send_colors(txbuf, first_send)?;
    //         first_send = false;
    //     }

    //     self.cs.set_high().unwrap();
    //     Ok(())
    // }
    pub unsafe fn _fill_with_framebuffer2(
        &mut self,
        raw_framebuffer: &[u8],
        fb_width: u16,
        fb_height: u16,
    ) -> Result<(), ()> {
        debug_assert_eq!(
            raw_framebuffer.len(),
            fb_width as usize * fb_height as usize * 2
        );

        self.set_address(0, 0, fb_width - 1, fb_height - 1)?;
        let width = fb_width as usize;
        let height = fb_height as usize;
        let row_bytes = width * 2;
        self.cs.set_low().unwrap();

        let mut first = true;

        for y in 0..height {
            let start = y * row_bytes;
            let end = start + row_bytes;
            let txbuf = StaticReadBuffer::new(raw_framebuffer[start..end].as_ptr(), row_bytes);
            self.dma_send_colors(txbuf, first)?;
            first = false;
        }

        self.cs.set_high().unwrap();
        Ok(())
    }

    pub unsafe fn fill_with_framebuffer<const W: usize, const H: usize, const N: usize>(
        &mut self,
        fb: &Framebuffer<Rgb565, RawU16, BigEndian, W, H, N>,
    ) -> Result<(), ()> {
        let size = fb.size();
        let width = size.width as u16;
        let height = size.height as u16;

        let raw_framebuffer = fb.data();

        self.set_address(0, 0, width - 1, height - 1)?;

        let mut first_send = true;
        self.cs.set_low().unwrap();

        let stride = width as usize * 2;

        for row in raw_framebuffer.chunks_exact(stride) {
            for chunk in row.chunks(BUFFER_SIZE) {
                let txbuf = StaticReadBuffer::new(chunk.as_ptr(), chunk.len());
                self.dma_send_colors(txbuf, first_send)?;
                first_send = false;
            }
        }

        self.cs.set_high().unwrap();
        Ok(())
    }

    pub fn fill_colors(
        &mut self,
        x: u16,
        y: u16,
        w: u16,
        h: u16,
        colors: impl Iterator<Item = Rgb565>,
    ) -> Result<(), ()> {
        //info!("x:{}, y:{}, w:{}, h:{}", x, y, w, h);
        self.set_address(x, y, x + w - 1, y + h - 1)?;

        let mut first_send = true;
        self.cs.set_low().unwrap();

        let mut i = 0;

        for color in colors.into_iter().take(w as usize * h as usize) {
            if i == BUFFER_PIXELS {
                let txbuf = StaticReadBuffer::new(addr_of!(DMA_BUFFER) as *const u8, BUFFER_SIZE);

                self.dma_send_colors(txbuf, first_send)?;
                first_send = false;
                i = 0;
            }
            unsafe {
                DMA_BUFFER[2 * i..2 * i + 2].copy_from_slice(&color.to_be_bytes()[..]);
            }
            i += 1;
        }
        if i > 0 {
            let txbuf = StaticReadBuffer::new(addr_of!(DMA_BUFFER) as *const u8, 2 * i);
            self.dma_send_colors(txbuf, first_send)?;
        }

        self.cs.set_high().unwrap();
        Ok(())
    }

    fn fill_color(&mut self, x: u16, y: u16, w: u16, h: u16, color: Rgb565) -> Result<(), ()> {
        self.fill_colors(x, y, w, h, iter::repeat(color))?;
        Ok(())
    }

    fn clip_rect(&self, area: &Rectangle) -> Option<Rectangle> {
        let display = Rectangle::new(embedded_graphics::prelude::Point::zero(), self.size());

        let clipped = area.intersection(&display);

        if clipped.size.width > 0 && clipped.size.height > 0 {
            Some(clipped)
        } else {
            None
        }
    }
}

impl<CS, Dm> OriginDimensions for RM67162Dma<'_, CS, Dm>
where
    CS: OutputPin,
    Dm: DriverMode,
{
    fn size(&self) -> Size {
        if matches!(
            self.orientation,
            Orientation::Landscape | Orientation::LandscapeFlipped
        ) {
            Size::new(536, 240)
        } else {
            Size::new(240, 536)
        }
    }
}

impl<CS, Dm> DrawTarget for RM67162Dma<'_, CS, Dm>
where
    CS: OutputPin,
    Dm: DriverMode,
{
    type Color = Rgb565;

    type Error = ();

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = embedded_graphics::Pixel<Self::Color>>,
    {
        let size = self.size();

        for Pixel(pt, color) in pixels {
            if pt.x < 0 || pt.y < 0 {
                continue;
            }
            if pt.x >= size.width as i32 || pt.y >= size.height as i32 {
                continue;
            }
            self.draw_point(pt.x as u16, pt.y as u16, color)?;
        }
        Ok(())
    }

    fn fill_solid(&mut self, area: &Rectangle, color: Self::Color) -> Result<(), Self::Error> {
        // self.fill_color(
        //     area.top_left.x as u16,
        //     area.top_left.y as u16,
        //     area.size.width as u16,
        //     area.size.height as u16,
        //     color,
        // )?;
        // Ok(())
        if let Some(clipped) = self.clip_rect(area) {
            self.fill_color(
                clipped.top_left.x as u16,
                clipped.top_left.y as u16,
                clipped.size.width as u16,
                clipped.size.height as u16,
                color,
            )?;
        }
        Ok(())
    }

    fn fill_contiguous<I>(&mut self, area: &Rectangle, colors: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Self::Color>,
    {
        // self.fill_colors(
        //     area.top_left.x as u16,
        //     area.top_left.y as u16,
        //     area.size.width as u16,
        //     area.size.height as u16,
        //     colors.into_iter(),
        // )?;
        // Ok(())
        if let Some(clipped) = self.clip_rect(area) {
            self.fill_colors(
                clipped.top_left.x as u16,
                clipped.top_left.y as u16,
                clipped.size.width as u16,
                clipped.size.height as u16,
                colors.into_iter(),
            )?;
        }
        Ok(())
    }
}

#[derive(Copy, Clone, Debug)]
pub struct StaticReadBuffer {
    buffer: *const u8,
    len: usize,
    descriptor: DmaDescriptor,
}

impl StaticReadBuffer {
    pub fn new(buffer: *const u8, len: usize) -> StaticReadBuffer {
        StaticReadBuffer {
            buffer,
            len,
            descriptor: DmaDescriptor::EMPTY,
        }
    }
}

unsafe impl DmaTxBuffer for StaticReadBuffer {
    type View = ();
    type Final = ();

    fn prepare(&mut self) -> Preparation {
        // SAFETY CONTRACT:
        // - buffer must be valid for `len` bytes
        // - must not be mutated during DMA
        // - must live until DMA completes

        assert!(!self.buffer.is_null());
        assert!(self.len > 0);

        // Reset descriptor for TX
        self.descriptor.reset_for_tx(true);

        // DMA requires *mut u8 even for TX
        self.descriptor.buffer = self.buffer as *mut u8;
        self.descriptor.next = core::ptr::null_mut();

        // Set size & length
        self.descriptor.set_size(self.len);
        self.descriptor.set_length(self.len);

        // CPU → DMA ownership handoff
        self.descriptor.set_owner(Owner::Dma);

        Preparation {
            start: &mut self.descriptor as *mut _,
            direction: TransferDirection::Out,
            accesses_psram: false,
            burst_transfer: BurstConfig::DEFAULT,
            check_owner: Some(true),
            auto_write_back: false,
        }
    }

    fn into_view(self) {}
    fn from_view(_: ()) {}
}

// use esp_hal::dma::dma_tx_buffer;

// dma_tx_buffer!(TX_BUF, 256);

// fn send_cmd(&mut self, cmd: u32, data: &[u8]) -> Result<(), ()> {
//     // Copy command + data into the DMA TX buffer
//     let len = data.len();
//     TX_BUF[..len].copy_from_slice(data);

//     // Get a DmaTxBuf view ready for transfer
//     let mut tx_buf = TX_BUF.prepare_tx(len);

//     // Then start a DMA SPI write (blocking or non‑blocking)
//     self.spi.write(&mut tx_buf).map_err(|_| ())?;

//     Ok(())
// }
