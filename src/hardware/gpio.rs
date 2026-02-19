use linux_embedded_hal::sysfs_gpio::Direction;
use linux_embedded_hal::Pin;
use anyhow::Result;

pub struct GpioLimb {
    pin_number: u64,
}

impl GpioLimb {
    pub fn new(pin_number: u64) -> Self {
        Self { pin_number }
    }

    /// Toggles a physical pin (1 for ON, 0 for OFF)
    pub fn set_state(&self, state: i32) -> Result<()> {
        let pin = Pin::new(self.pin_number);
        pin.export()?; // Tell the OS we want to use this pin
        pin.set_direction(Direction::Out)?; // Set as Output
        pin.set_value(state as u8)?; // 1 = High, 0 = Low
        
        println!("🦀 Hardware: Pin {} set to {}", self.pin_number, state);
        Ok(())
    }
}
