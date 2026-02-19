use linux_embedded_hal::sysfs_gpio::Direction;
use linux_embedded_hal::Pin;
use anyhow::Result;

pub struct GpioLimb { pin_number: u64 }

impl GpioLimb {
    pub fn new(pin_number: u64) -> Self { Self { pin_number } }

    pub fn set_state(&self, state: i32) {
        #[cfg(feature = "native_hw")]
        {
            // Real RISC-V/ARM Hardware logic
            use linux_embedded_hal::Pin;
            let pin = Pin::new(self.pin_number);
            let _ = pin.export();
            let _ = pin.set_value(state as u8);
        }

        #[cfg(not(feature = "native_hw"))]
        {
            // Laptop Mock logic
            println!("MOCK HW: Pin {} set to {}", self.pin_number, state);
        }
    }
}
